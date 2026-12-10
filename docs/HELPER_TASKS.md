# Tasks for the helper AI (works next to the main session without clashing)

Ali has a second AI helping. **Updated 2026-12-09 (midday).** All sessions' work is merged into **`main`** (the
phone app, photos and files, Connections, the code box line-end fix, your Tasks 16–23). **Helper: make each
`helper/<topic>` branch from the latest `main`**, never work on `main` or a `ccr-*` branch, and change only the files
listed for your task. The phone code (`app/phonelink/`, `phone_app.rs`, `MobileApp.tsx`, `mobile.ts`, `app/mobile/`)
belongs to the main session, **except for Tasks 33–36 (Phase 3), which Ali gave to the helper on 2026-12-09**.

## Status (main session, 2026-12-10) — READ THIS FIRST
- **Merged into `main`** (all tests green; one Windows build for the lot): `helper/tasks-33-36`, `helper/hs2-hs5`
  (+ `pdf-handwriting`), `helper/skills-screen`, `helper/attune-support` (Part 1, the support helper) and
  `helper/tasks-25-32` up to Task 25's 667f050. Thank you. Your lessons were numbered **110–118** in `docs/LESSONS.md`
  (HELPER_NOTES says which is which). **Start every new branch from the latest `main`**, and before you push, merge the
  latest `main` into your branch (it moved a lot today).
- **Your Task 32 bug is fixed on `main`** (WhatsApp zip names Windows refuses): `chat_export.safe_part` / `safe_rel`,
  the same rule as the phone. The generator also found a 2nd bug (a ":" anywhere in the first part dropped the file);
  fixed. Your failing test passes now; don't change it.
- **Done by the main session today, don't redo:** Task 26's phone screen ("📥 Shared with Super App" in
  `MobileApp.tsx`, the S5 photo sheet + one Add); Task 28 wired in (the model's `calc` tool, `MathsHelper::find_calc`,
  packed for Windows, calc tests run on the packed Python); Task 29 picks built (IN3 drive choice + WZ3 "Next: …");
  every answer's steps now fold like Claude's (results, Undo lines and failures stay shown); fsrs + tzdata added to
  the Windows lock.
- Ali said "do what's best" for the waiting picks: MOCKUPS.md (2026-12-10 row) says what was chosen for him.
- Next for you, in order: **Tasks 48–52** below.

## Tasks 48–52 (2026-12-10)

## Task 48 — Finish Task 25: the picture model, and an options page for Ali
Branch `helper/picture-model` (from `main`). Finish the measure (InternVL3-2B, the 2B re-time on the quiet machine),
then write the result table in HELPER_NOTES (right answers / 30, median seconds, peak MB, licence, file size), and make
`mockups/picture_model_options.html` (the usual page rules: checkbox + note per option, sticky "Copy my picks" bar,
light + dark, 1280 + 390, English only). Each option shows the "Ask about it" photo answer screen with a REAL answer
the model gave on one of your 30 test pictures (no invented answers). Mark one **Recommended**, say why in one line.
Don't publish it and don't change the app.

## Task 49 — Finish Task 32: the rest of the Windows-only sweep
Branch `helper/windows-sweep-2` (from `main`). The office_pages re-run and the desktop check you had pending. Same rules
as Task 32: a real bug gets a failing test and a note naming the fix (the main session fixes it in the one shared
place); a test rule that only fails because of the test machine is fixed openly. Report before → after numbers.

## Task 50 — Attune link (AT-U1 … AT-U6), Part 2 of `helper/attune-support`
Continue on `helper/attune-support` (merge the latest `main` into it first). Build exactly the combined page Ali OK'd
(AT-U1–U6: W3 tasks + budgets + receipts, H1 the paired encrypted link, P1 no public users now, A3 rules set once).
Engine + tests first (10,000 + held-out, broken versions caught); screens in light + dark, 1280 + 390, English only;
lesson + HANDOFF-style entry in HELPER_NOTES. Attune itself is not in this session: build only the Super App side and
a stand-in, and say plainly what needs the real Attune.

## Task 51 — Strength test: Egyptian / formal Arabic answers (PLAN Phase 1 item; measure only)
Branch `helper/strength-arabic`. Like Task 27 for maths: a generator of Arabic questions with known right answers
(dates, numbers, Ali's crane-work words, Egyptian vs formal, mixed Arabic/English, HARD mode), a grader by code, and the
honest pass rate per model with the scripted stand-in model (the real models run on the PX13 later). Nothing in the
app changes. Report the share of different shapes (aim ≥ 60 %).

## Task 52 — Options page: the phone app's Settings screen (Phase 3; mock-ups only)
The phone app has no Settings yet (that's why U5 wasn't done). `mockups/phone_settings_options.html`: 4–6 options for
where Settings lives and what's in it (pairing / forget this laptop, Wi-Fi-only rule, storage used, theme, about +
licences), each drawn at 390 px light + dark with the real numbers the phone shows today (`mobile.ts` preview).
Recommended marked. Don't publish; the main session publishes it in Ali's account.

## Status (main session, 2026-12-09, midday)
- Your 5 options pages are published and Ali answered: fleet "I won't do cranes now"; quotes, customers, dashboard
  saved for later (don't build them); Connections OK'd and **built** (Settings → Connections).
- **Task 24 is done** (the word index is on `main`): skip it. Do Tasks 25–31, then **Task 32** (new: find the next
  Windows-only failures before the build does).
- The repository is **public**: never put Ali's private data (clients, prices, plates, phone numbers) in a file.
- Commit messages: no `[skip ci]` (the permission check refuses it; only pushes to `main` start a build).

## Status (main session, 2026-12-09)
- **Merged into `ccr-7bdf4205-ndo9me`:** Tasks 16 (licence part), 17, 18, 19, 20, 21, 22, 23 and your branch
  `ccr-f1e0b890-sxka2i` (licences screen, old-copies line, code box Windows fix). Thank you. Your "Lesson 93" became
  **Lesson 94** and your HANDOFF "(38)" became **(38b)**: the main session had already used those numbers.
- Your 5 options pages (fleet, quotes, customers, dashboard, connections) wait for the main session to publish them in
  Ali's account; **don't build any of them** until Ali picks.
- Task 16 measuring is still blocked by the build permission; it stays open.
- Next for you, in order: **Tasks 24–31** below (Ali, 2026-12-09: "do more tasks for the helper ai").

## Status (main session, 2026-12-08, night)
- Merged into `ccr-7bdf4205-ndo9me`: Tasks 13, 14, 15 (from your branch `ccr-f1e0b890-sxka2i`). Thank you. Re-run after
  the merge: engine `download` 10 + `speech_memory` 6 + `catalog` 2 passed; pytest transcribe 14 passed / 1 skipped.
- **Clash, kept openly:** Ali also picked on the main session's "not sure" page (A + W, NS-U1–U6 OK) and that is built
  (`transcribe.py` `doubt_words`, Lesson 85). Your N-E pages are kept as `mockups/notsure_*_ne.html` and your measure as
  `sure_words_ne.py` (`test_sure_words.py` imports it). Ali decides which stays; **don't build N-E** until he says.
  Your lessons are 82–84; mine became 85.
- Please use the branch names asked (`helper/<topic>`), and leave `HANDOFF.md`, `MOCKUPS.md`, `docs/LESSONS.md` to the
  main session (write in `docs/HELPER_NOTES.md`): two sessions editing them made merge conflicts this time.
- Next for you, in order: Tasks 16–23 below (20–23 added the same night; Ali: "finish the app asap").
- Update (later the same night): your N-E build is merged and is the app's "not sure" look now; A + W is archived
  (`archive/notsure-aw/`, Lesson 86). Your measure is `sure_words.py` again (`sure_words_ne.py` removed).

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

## Task 14 — Options page: "Not sure" marks (Ali decides; mock-ups only) — **DONE by the main session 2026-12-08, skip it** (`mockups/notsure_options.html`, published in Ali's account)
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

## Task 16 — Jais-ASR measured against today's speech model (measure only, Ali's "as accurate as possible")
Branch `helper/jais-asr`. Files: `app/sidecar/transcribe/` measure scripts only (+ `docs/HELPER_NOTES.md`).
Today: Qwen3-ASR-1.7B Q8_0 = **9.35 %** word errors on FLEURS ar_eg test 428 (11.41 % on train 300); numbers in
HELPER_NOTES "Speech accuracy and word marks". Jais-ASR needs its makers' patched engine.
- First the licence of the model **and** of the patch (MIT / Apache-2.0 / BSD only; if not, stop and write why).
- Build the patched engine on Linux (exact commit), convert/quantise if needed, run the **same** 300 + 428 clips with
  `asr_eval.py` scoring. Report WER, bad clips (WER ≥ 30 %), seconds per clip, memory, both sets.
- Write whether its token scores can feed the "not sure" rules (do they exist, same shape?).
No app changes; nothing downloaded to Ali's devices.

## Task 17 — Options page: crane fleet manager (Phase 4; Ali decides; mock-ups only)
Branch `helper/fleet-options`. Files: `mockups/fleet_options.html`, `docs/HELPER_NOTES.md`.
Ali's company (150 people) runs cranes from XCMG, Sany, Hitachi, Liebherr, Demag, Terex, Zoomlion and Grove,
20–500 t, built 1987–2008. Make 4–6 options of the **same** fleet screen (list + one crane's page): where each crane
is, next service / inspection dates, hours, which job it is on, papers that expire, and what needs Ali today. Use a
realistic sample of about 12 cranes (mark it "sample"; numbers and dates must add up). Every option: checkbox + note,
sticky "Copy my picks" bar (localStorage in try/catch), light + dark, desktop + phone (390 px), English only, one
"Recommended". Search GitHub first for MIT/Apache fleet/asset trackers and note ideas + licences. Don't publish; the
main session publishes in Ali's account.

## Task 18 — Options page: quotes and invoices for crane hire (Phase 4; mock-ups only)
Branch `helper/quote-options`. Files: `mockups/quote_options.html`, `docs/HELPER_NOTES.md`.
Same page rules as Task 17. A crane-hire quote → invoice: crane + hours/days, mobilisation, operator, overtime,
Egyptian VAT 14 %, discount, deposit, EGP with a USD line. 4–6 options of the quote screen and the printed PDF.
**Every total must add up** (write a small checker in the page that recomputes each total and shows ✓ — code checks
money, per CLAUDE.md). Don't publish.

## Task 19 — Phone offline search: speed and correctness on a big library (measure + tests)
Branch `helper/phone-search`. Files: `app/phonelink/tests/` only (+ `docs/HELPER_NOTES.md`).
`app/phonelink/src/offline.rs` `search` runs on the phone with the saved copy of a library (`SavedLib`, `Passage`).
- Generator: 10,000 queries over libraries of 1,000 / 20,000 / 50,000 passages (Arabic + English + mixed, Eastern
  digits, spelling variants ة/ه, أ/ا, ى/ي, extra spaces, cut-off words). Check the expected page is found and ranked
  first where it is clearly the best; held-out seeds; shapes ≥ 60 %.
- Time per search at each size (release build) and memory of the saved copy. If a size is slow (> 150 ms), say where
  the time goes; **don't change `offline.rs`** — write the proposed change in the notes for the main session.

## Task 20 — Options page: customers and jobs board (Phase 4 CRM; mock-ups only)
Branch `helper/crm-options`. Files: `mockups/crm_options.html`, `docs/HELPER_NOTES.md`.
Same page rules as Task 17. Ali's crane-hire customers (contractors, factories, ports) and their jobs: enquiry →
quote → booked → on site → invoiced → paid. 4–6 options (board by stage, list + customer page, calendar of
bookings, map-free "today" view…), each showing which crane is booked where (link to Task 17's fleet) and who to
call today. Sample data marked "sample", about 15 customers and 25 jobs, numbers and dates that add up. Search
GitHub for MIT/Apache CRMs first and note ideas + licences.

## Task 21 — Options page: the company dashboard (Phase 4; mock-ups only)
Branch `helper/dashboard-options`. Files: `mockups/dashboard_options.html`, `docs/HELPER_NOTES.md`.
Same page rules. Read the `dataviz` guidance if your tools have it. One screen for Ali each morning: cranes
working / idle / in service, money this month (quoted, invoiced, paid, owed), papers expiring, jobs today. 4–6
options; every number computed in the page from one sample table, with a ✓ checker that the totals agree.

## Task 22 — The engine as a quiet service on Windows (Phase 0 item; code + tests, Windows part measured on CI later)
Branch `helper/engine-service`. Files: `app/engine/src/service.rs` (new) + its tests (+ `docs/HELPER_NOTES.md`).
PLAN Phase 0: "Hidden engine service: starts with Windows, self-repair". Write the part that decides and the part
that writes the Windows set-up, **without running it**: a per-user Scheduled Task (no admin) or Run key — measure
which needs no admin on Windows 11 from the docs, with sources. Code builds the exact task XML / command line
(quoted paths with spaces and Arabic letters), a health check + restart rule reusing `supervisor`, and an
"undo" that removes exactly what it added. Tests: 10,000 generated paths/users (spaces, Arabic, OneDrive folders,
long paths) → the XML parses and round-trips. No `.github/workflows` changes; nothing run on Ali's PC.

## Task 23 — Options page: connections to other apps (Phase 5 MCP; research + mock-ups)
Branch `helper/connect-options`. Files: `mockups/connect_options.html`, `docs/HELPER_NOTES.md`.
Which outside apps should the Super App talk to first (Gmail, Google Drive, WhatsApp Business, Outlook, Excel
files on OneDrive…), and how: MCP servers (licence MIT/Apache only, exact versions), what each can read or send,
and the "ask before send" screen (CLAUDE.md: nothing is sent by itself). 4–6 options of the Connections screen +
the ask-first card, privacy notes per connection. Same page rules.

## Task 24 — Phone offline search: the word index (build your Task 19 proposal) — **DONE by a main session 2026-12-09 (`offline::Index` + `search_in` on main), skip it**
Branch `helper/phone-index`. Files: `app/phonelink/src/offline.rs`, `app/phonelink/tests/` (+ `docs/HELPER_NOTES.md`).
Your Task 19 found 176 ms per slow query at 50,000 passages on this box (a phone is 2–4× slower). Build the word
index you proposed: made once when the saved copy is loaded, same results as today (the old `search` stays as the
reference in the tests). Tests: your 10,000-query generator + held-out seeds give **exactly the same top results**
as the old way, and the slow-query time before → after at 1,000 / 20,000 / 50,000 (release build), plus memory
before → after. Goal: under 50 ms at 50,000 here. Don't change anything else in `phonelink`.

## Task 25 — The picture model for "Ask about it" (research + measure; nothing in the app)
Branch `helper/picture-model`. Files: `docs/HELPER_NOTES.md` (+ scripts under `scripts/picture_model/` if needed).
The phone's 4th photo choice "Ask about it" needs a model that reads pictures (site photos, crane plates, papers,
Arabic and English). Find 3–5 candidates that run in llama.cpp (GGUF + mmproj): licence (Apache/MIT only; say
openly if a licence is custom), download size, memory at Q4/Q8, Arabic text reading. Measure on 30 test pictures you
make or that are free to use (say the licence of each): right answers per model, seconds per picture on this box.
Recommend one (marked "Recommended") with exact repo + commit. Nothing downloaded on Ali's devices.

## Task 26 — Phone: Android "Share to Super App" (probe + code, no APK released)
Branch `helper/android-share`. Files: `app/mobile/src-tauri/` only (+ `docs/HELPER_NOTES.md`).
Ali wants to share a photo or PDF from WhatsApp / Gallery / Files straight into the app. Find how in Tauri 2 on
Android (a share-target intent filter in the Android manifest + a small plugin or the existing one), MIT/Apache
only, exact versions. Write it so a shared file lands in the same waiting list as `mobile_file` / `mobile_photos`
(call those, don't copy them). Test what can be tested here (file name cleaning, size limits: reuse
`phone_side.rs` rules); say plainly what can only be tried on the real phone.

## Task 27 — Strength test: maths (Phase 1 item; measure only)
Branch `helper/maths-strength`. Files: `app/sidecar/maths/strength/` (new) (+ `docs/HELPER_NOTES.md`).
`app/sidecar/maths/solver.py` already solves with SymPy. Build the maths strength test from PLAN: a generator of
10,000 problems from easy to very hard (equations, systems, derivatives, integrals, limits, matrices, word problems
in Egyptian Arabic and English, Eastern digits), each with a checked answer. Report the solver's pass rate per
level, and which kinds fail. Don't change `solver.py`: list the failures and the proposed fix for the main session.

## Task 28 — Tools: unit converter + date and money maths (Phase 1 item; code + tests)
Branch `helper/calc-tools`. Files: `app/sidecar/calc/` (new) (+ `docs/HELPER_NOTES.md`).
Exact helpers the model calls (CLAUDE.md: code checks money, measurements, dates): units Ali uses (t, kg, kN,
m, ft, bar, psi, kW, hp, L, gal), dates (working days with Egyptian Friday/Saturday weekend and a holiday list you
cite, "3 weeks from…", age of a crane from its year), money in EGP with exact decimals (no floats), VAT 14 %. Input
in Arabic or English words and digits. 10,000-case generator + held-out + HARD mode; shapes ≥ 60 %.

## Task 29 — Options page: the installer and the 3-screen first-run wizard (Phase 0; mock-ups only)
Branch `helper/wizard-options`. Files: `mockups/wizard_options.html` (+ `docs/HELPER_NOTES.md`).
Same page rules as Task 17. What Ali sees the first time he opens the app on the PX13: hardware check (96 GB, GPU),
the recommended models with sizes and download time, the phone link, and where his files live. 4–6 options of the
3 screens; reuse the look of `mockups/models_screen_options.html`. Real PX13 numbers; mark guesses "sample".

## Task 30 — Memory probe: the deciding part (Phase 0 item; code + tests, nothing run on Ali's PC)
Branch `helper/memory-probe`. Files: `app/engine/src/memory_probe.rs` (new) + its tests (+ `docs/HELPER_NOTES.md`).
Read `docs/MODELS.md` "Using all 96 GB" and `app/engine/src/probe.rs` / `hardware.rs` first (reuse, don't copy).
Write the part that tries the ways in order and picks the first that works, from measured results passed in (so
it is testable here): the exact llama.cpp settings per way, a "fits?" rule for teams A/B/C with a safety margin,
and a clear line for Ali when none fits. 10,000 generated machines (RAM, GPU share, model sizes) → the pick matches
a simple reference rule; held-out seeds.

## Task 31 — Options page: the "Skills" screen (Phase 1; mock-ups only)
Branch `helper/skills-options`. Files: `mockups/skills_options.html` (+ `docs/HELPER_NOTES.md`).
Same page rules. Read `app/engine/src/skills.rs` first. Skills are Claude-format skill files, picked by the app on
its own, with an "Add skill" button. 4–6 options: list of skills, one skill's page (what it does, when it was used,
on/off), "Add skill" from a file, and how the chat shows which skill it used. Use Ali's real work (cranes, quotes,
PDFs, Turkish practice) as the sample skills.


## Task 32 — Find the next Windows-only failures before the build does (tests + notes; no app screens)
Branch `helper/windows-sweep` from the latest `main`. Files: `app/desktop/src-tauri/tests/*` **except** `code_chat.rs`
and `phone*.rs`, `app/engine/tests/*`, `app/sidecar/**/test_*.py`, `docs/HELPER_NOTES.md`.
Every Windows run so far stopped on one Linux-only assumption at a time (`python3`, `/` vs `\`, cp1252, `\r\n`,
missing LOCALAPPDATA), and each run costs ~40 minutes. Read every test and the code it drives, and list each place
that would behave differently on Windows: line ends in files or pipes, path separators and drive letters (`C:\`),
case-insensitive names, `/tmp`, a file still open can't be deleted or renamed, executable bits, `PATH` with `;`,
long paths (> 260), reserved names (`CON`, `NUL`, `aux.txt`), time zones, `\n` inside expected strings.
- **Real app bug** (Ali would see it on Windows) → write a test on your branch that fails on Windows and explain the
  fix in HELPER_NOTES; the main session fixes the app. **Wrong test rule** (the app is right) → fix the test on your
  branch and say so openly.
- Prove what you can here: `rustup target add x86_64-pc-windows-gnu`, then `cargo check --target
  x86_64-pc-windows-gnu --tests` per crate; Python helpers with `python3 -X utf8` under a cp1252 `localedef` locale.
- Report a table: place · what happens on Windows · bug or test rule · fixed where. Don't start any GitHub run.
- Commit messages without `[skip ci]` (the permission check refuses it; only pushes to `main` start a build).


---
# Phases 3, 5 and 6 — given to the helper (Ali, 2026-12-09: "I want phase 3, 5, 6 to be given to the other AI")

**How to work through them.** Read `docs/FULL_PLAN.md` §8, §9, §10, §11, §12 and `docs/PRINCIPLES.md` first. Order:
1. **Options pages first** (Tasks 33, 35, 37, 39, 41, 43, 47): Ali picks from them, so they unblock everything else.
   Each page: 4–6 options per question, each with a mock-up of its screen (desktop 1280 + phone 390), checkbox + note
   box per option, sticky "Copy my picks" bar (localStorage in try/catch), light + dark, English only, one option per
   question "Recommended" with one line why, example numbers that add up, labelled "Example". Publish nothing: the
   main session publishes in Ali's account and logs it in MOCKUPS.md. Put any research (licences, versions, sources)
   in HELPER_NOTES.
2. **Engines with exact answers** (Tasks 38, 42, 44, 45, 46): no screen; code + the 10,000-case generator +
   held-out seeds + a 2,500 sample in the unit tests + at least two broken versions that the tests catch.
3. **Build a screen only after Ali's picks and his OK on the combined page** (the main session makes the combined page).

**Rules for all of them:** licences MIT / Apache-2.0 / BSD only (flag anything else, never add it); exact versions;
nothing is sent, paid, deleted or installed without asking Ali; nothing leaves the laptop by itself; the repository is
public (example data only, labelled); never change the Attune project (Attune launches first; the Super App only
talks to it); one branch per task `helper/<topic>` from the latest `main`; results, numbers and the lesson
(LESSONS format) in `docs/HELPER_NOTES.md`; no `[skip ci]`; don't start GitHub runs.

## Phase 3 — Phone + Attune link

## Task 33 — Options page: the Attune link (research + mock-ups)
Branch `helper/attune-link-options`. Files: `mockups/attune_link_options.html`, `docs/HELPER_NOTES.md`.
FULL_PLAN §10–11: the Super App sends tasks, budgets and receipts to Attune and lends Attune's agents the laptop's
models; public Attune users connect to **their own** computer, never Ali's. Questions to show:
- **W (what goes to Attune):** tasks only · tasks + budgets · + receipts (from the phone photos) · everything, asked each time.
- **H (how Attune's agents reach the laptop):** through the same paired, encrypted phone link (iroh, already built) ·
  a local API on Wi-Fi only · both.
- **P (public Attune users):** not now · their own laptop with the same pairing · later as a paid feature.
- **A (who approves):** each item asks · a daily batch to approve · rules Ali sets once.
Research (in notes): how Attune could call the laptop without changing Attune now (a documented request format the
Attune team adds later), privacy per item, what happens when the laptop is off (the waiting list, as the phone U7).

## Task 34 — Attune auto-tester: probe (measure; no Attune changes)
Branch `helper/attune-autotest-probe`. Files: `app/attune-test-probe/` (new), `docs/HELPER_NOTES.md`.
FULL_PLAN §11: scripted taps + screenshots on an Android emulator (later Ali's phone by USB) → a bug report Ali
brings to Claude. Prove here what can be proved: an MIT/Apache driver (e.g. adb + a scripted runner; pick one,
check its licence, pin the version), a script format in plain words ("open Budgets, tap Add, type 250, check the
total says 1,250"), a report (steps, screenshot names, pass/fail, where it differed). Use a tiny sample APK you build
or a public open-source one, not Attune. Write what needs the PX13 (emulator speed, USB phone). No Attune code.

## Task 35 — Options page: Gmail support agent for Attune
Branch `helper/support-agent-options`. Files: `mockups/support_agent_options.html`, `docs/HELPER_NOTES.md`.
FULL_PLAN §8: reads and sorts, answers **only approved matches**, drafts the rest; **money, privacy, account and
angry users always go to Ali**; hard ones to Ali, then Claude; a daily summary. Options: inbox look (list · board by
kind · "Needs you" first); how an approved answer is shown before it goes (always ask · ask only the first 20 times ·
never ask for exact matches); the daily summary (morning card · email to Ali · in the brief). Example: 40 emails in a
day, counts per kind that add up. Nothing is sent from the page.

## Task 36 — Support agent: the "always goes to Ali" checker (engine only, no sending, no Gmail)
Branch `helper/support-rules`. Files: `app/sidecar/support/` (new: `rules.py`, `test_rules.py`), `docs/HELPER_NOTES.md`.
Code that decides, before any model answer: does this email touch money (refund, charge, price, card, subscription),
privacy (delete my data, export, password, login), the account, or is the writer angry → **always Ali**. Arabic
(Egyptian + formal), English and mixed; HARD cases (typos, Arabizi like "flosy", emoji, quoted older mails, signatures,
"not angry, just asking"). The rule must lean to safety: a missed money mail is worse than an extra one for Ali.
Report misses and extra flags separately on 10,000 generated + held-out, and on 50 hand-written realistic ones.

## Phase 5 — Power

## Task 37 — Options page: the personal agent on Telegram / WhatsApp
**Status (2026-12-09): done by the main session on `ccr-21df769a-tg6aii`, don't redo. page done: https://claude.ai/artifact/Hz9SZPju9J8MKoMbZ8S4X9 (C3 / D2 / K1 recommended), waiting for Ali's picks.**
Branch `helper/personal-agent-options`. Files: `mockups/personal_agent_options.html`, `docs/HELPER_NOTES.md`.
FULL_PLAN §8: always on, remembers Ali, works in the background, reachable on Telegram / WhatsApp. Research the
official ways (Telegram Bot API; WhatsApp Business Platform: costs, a business number, rules), what passes through
their servers (privacy: say it plainly), and a no-outside-server option (the phone app itself). Options: channel
(Telegram · WhatsApp · the Super App phone app only · several); what it may do alone (nothing · read-only answers ·
small tasks Ali listed); how it asks before acting. Example conversation in Egyptian Arabic about a crane booking.

## Task 38 — Automation builder: the engine for "when X → do Y" in plain words (no screen)
**Status (2026-12-09): done by the main session on `ccr-21df769a-tg6aii`, don't redo. built: `app/sidecar/automation/` (10,000 + held-out 3030303: 0 wrong, 66 shapes; 3 broken versions caught; Lesson 105).**
Branch `helper/automation-engine`. Files: `app/sidecar/automation/` (new), `docs/HELPER_NOTES.md`.
FULL_PLAN §8 example: "When an RFQ email arrives → add it to the board → extract the data → remind me in 2 days."
Build the safe core: a rule format (trigger, conditions, steps), a checker that refuses unsafe steps unless marked
"asks Ali" (send, pay, delete, install), a **dry run** that shows exactly what would happen without doing it, a
time engine for "in 2 days / every Sunday 9:00 / first working day of the month" using the app's Egyptian weekend
and holidays (`app/tools` date maths), and an undo log. Tests: 10,000 generated rules + held-out (dry run = what a
separate simple model of the rule expects; unsafe steps never run without the ask flag). The model turning Ali's
words into a rule comes later (main session); write the exact format it must produce.

## Task 39 — Options page: PC control (with an emergency stop)
**Status (2026-12-09): done by the main session on `ccr-21df769a-tg6aii`, don't redo. page done: https://claude.ai/artifact/GYegesehJSbr1cvFJ4yjny (M2 / W2 / S3 / F2 recommended), waiting for Ali's picks.**
Branch `helper/pc-control-options`. Files: `mockups/pc_control_options.html`, `docs/HELPER_NOTES.md`.
FULL_PLAN §12: least privilege, allowed apps and folders only, read-only by default, an **emergency stop key**,
always asks before delete/send/pay/install/system settings. Research MIT/Apache ways to control Windows (UI
Automation, keyboard/mouse, app scripting) and their risks. Options: what it may control (nothing until asked ·
listed apps · everything with asks); how Ali watches (live view · step list · after-report); the stop key; how
"allowed folders" are chosen. Example: "rename the 12 site photos in this folder by date" with the plan shown first.

## Task 40 — Self-improving app: research note + options page
**Status (2026-12-09): done by the main session on `ccr-21df769a-tg6aii`, don't redo. page done: https://claude.ai/artifact/RDhCgJp665Cr6cpWyR4QKk (SI2 / P1 / U1 recommended), waiting for Ali's picks.**
Branch `helper/self-improve-options`. Files: `mockups/self_improve_options.html`, `docs/HELPER_NOTES.md`.
FULL_PLAN §12: Git rollback for any code the app changes in itself; tests decide. Options: what it may change
(nothing · its own skills and templates · small screen fixes · code, with Ali's OK each time); how a change is
proven (all tests + its own new test); how Ali undoes it (one button = Git rollback). Write plainly what is risky.

## Task 41 — Options page: the folder organizer (plan first, never deletes)
**Status (2026-12-09): done by the main session on `ccr-21df769a-tg6aii`, don't redo. page done: https://claude.ai/artifact/9U56s4NA4YzATRQ5HDEXbc (O1 / V1 / U1 recommended), waiting for Ali's picks.**
Branch `helper/organizer-options`. Files: `mockups/organizer_options.html`, `docs/HELPER_NOTES.md`.
FULL_PLAN §8: shows the plan first, keeps an undo log, **never deletes**. Options: by type · by date · by project/
crane/site · Ali's own rules; how the plan is shown (tree before/after · list of moves); undo (one button · per move).
Example: a messy Downloads folder of 60 files with sizes that add up.

## Task 42 — Folder organizer engine (no screen)
**Status (2026-12-09): done by the main session on `ccr-21df769a-tg6aii`, don't redo. built: `app/sidecar/organizer/` (10,000 + held-out 6060061: 0 wrong, ~300 shapes; Lesson 104).**
Branch `helper/organizer-engine`. Files: `app/sidecar/organizer/` (new), `docs/HELPER_NOTES.md`.
Plan → apply → undo: a plan of moves only (never delete, never overwrite: "name (2).ext"), applied in one go with
a log written first, undo puts every file back exactly (SHA-256 before = after). HARD cases: Arabic names, spaces,
same names, long paths, read-only files, a file open elsewhere (skip and say so), a folder inside itself, links.
10,000 random folders + held-out; a broken version that overwrites or deletes must be caught.

## Phase 6 — Extras (one module at a time; Ali picks the order)

## Task 43 — Options page: which extra comes first (a menu of modules)
**Status (2026-12-09): done by the main session on `ccr-21df769a-tg6aii`, don't redo. page done: https://claude.ai/artifact/NMyBecrGuCubDGpr4znJVM (X1 sign documents recommended first), waiting for Ali's order.**
Branch `helper/extras-menu`. Files: `mockups/extras_menu.html`, `docs/HELPER_NOTES.md`.
One page, one mini mock-up per module from FULL_PLAN §9.3, §9.5, §9.6, §9.7: interior-design studio (kitchen
builder first), sign documents, video editing, language tutor (Turkish practice) + flashcards, idea inbox / diary,
receipt scanner → Attune, food assistant (never pays), screen helper / clipboard magic, offline voice assistant.
For each: what it does in one line, how long to build (honest), what it needs (PX13, a model, licences), and a
checkbox to order them 1, 2, 3…. Mark one "Recommended first" with why.

## Task 44 — Sign documents: the tamper seal + audit trail (engine only)
**Status (2026-12-09): done by the main session on `ccr-21df769a-tg6aii`, don't redo. built: `app/sidecar/pdf/seal.py` (10,000 + held-out 7700123: 0 wrong, 59 shapes; Lesson 101).**
Branch `helper/sign-seal`. Files: `app/sidecar/pdf/seal.py` + `test_seal.py` (new), `docs/HELPER_NOTES.md`.
FULL_PLAN §9.6 (idea from SignuDoc, MIT): after signing, a SHA-256 fingerprint of the signed PDF and an audit trail
(who, when, which pages); opening a changed file warns "changed after signing" and says roughly where (page). The PDF
app already places signatures: don't change its screen. Tests: 10,000 random PDFs + held-out with random small
edits (one letter, a page added, metadata only); every real change is caught, a plain re-save with no change is not
called "changed" (say honestly if that can't be told apart). Legal note in HELPER_NOTES (Egypt: binding e-signatures
go through licensed providers).

## Task 45 — Kitchen builder: the cutting list by code (engine only)
**Status (2026-12-09): done by the main session on `ccr-21df769a-tg6aii`, don't redo. built: `app/sidecar/design/cutlist.py` (10,000 + held-out 9090017: 0 wrong, 70/72 shapes; Lesson 103).**
Branch `helper/kitchen-cutlist`. Files: `app/sidecar/design/` (new: `cutlist.py`, `test_cutlist.py`), `docs/HELPER_NOTES.md`.
FULL_PLAN §9.7 A + PRINCIPLES §6: parametric units (base, wall, tall; width, height, depth, shelves, doors, drawers,
board thickness, edge banding) → an exact cutting list (part, size, count, edge banding per side), totals (board area,
sheets needed with a stated cutting rule, edge banding metres), exported to Excel (real formulas) and CSV. 100 %
exact by code. Tests: 10,000 random kitchens + held-out vs a separate simple calculation; sizes in mm; HARD inputs
(Arabic digits, "60 cm", "0.6 m", "600mm"). Sheet nesting may be a simple honest rule (say which).

## Task 46 — Flashcards with spaced repetition (engine only)
**Status (2026-12-09): done by the main session on `ccr-21df769a-tg6aii`, don't redo. built: `app/sidecar/learn/cards.py` (10,000 study days + held-out 5150001: 0 wrong, 24/24 shapes; Lesson 102).**
Branch `helper/flashcards-engine`. Files: `app/sidecar/learn/` (new), `docs/HELPER_NOTES.md`.
FULL_PLAN §9.5 (like Anki; Turkish practice is Ali's first use). Pick a scheduler with a safe licence (FSRS has MIT
implementations; check and pin), store cards in SQLite, due dates with Ali's time zone, import from a CSV and from a
library page. Tests: 10,000 simulated study days + held-out (no card lost, due dates match a separate model, a card
answered "again" comes back sooner). No screen.

## Task 47 — Video editing: licence check first, then an options page
**Status (2026-12-09): done by the main session on `ccr-21df769a-tg6aii`, don't redo. page done: https://claude.ai/artifact/1zAGysMngbB5bM2YxVQqtE (V1 Windows Media Foundation + WebCodecs recommended; FFmpeg needs Ali's decision).**
Branch `helper/video-options`. Files: `mockups/video_options.html`, `docs/HELPER_NOTES.md`.
FULL_PLAN §9.3 names FFmpeg. **FFmpeg is LGPL/GPL**, which our rules don't allow inside the app. Research honestly:
an LGPL-only FFmpeg run as a separate program (what that means for selling the app), and MIT/Apache/BSD alternatives
(and what they can't do). Write it plainly for Ali to decide. Then the options page: cut and join, silence removal,
Arabic/English subtitles (the Transcriber already makes SRT), logo/music/text, resize per platform, compress; layouts
(timeline · steps · "say what you want"). Example: a 3-minute site video → a 45-second post.
