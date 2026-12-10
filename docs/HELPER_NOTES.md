# Helper notes — results from the helper AI (the main session copies them in)

Newest first. Each entry: status, branch, numbers, open points. Lessons in LESSONS format sit under their task.

## Skills screen progress (`helper/skills-screen`, started 2026-12-09)

Ali's picks SL3 · SP2 · SA4 · SC3 ("exactly like Claude in everything"); building SK-U1…SK-U6.

| Part | Status |
|---|---|
| SK-U1 Claude format (parse, zip, export) | ✅ + header made Claude-safe on save (quotes only where Claude's YAML needs them); generator HARD +6 shapes |
| SK-U2 name + description only, `read_skill` on demand, more than one skill | ✅ built + tested (generator 2,500 / 10,000 + held-out: 0 wrong) |
| SK-U5 grouped cards + skill page (About · Used in · File) | ✅ built; screenshots to do |
| SK-U3 steps folded when done, chip + "Not this skill" | ✅ built; screenshots to do |
| SK-U6 + Add skill menu + check card | ✅ file · folder · drop · made in chat, same check card |
| SK-U4 programs only in the code box, after Ali allows | ✅ asks (why: skill), No → not run; tested |

### HANDOFF-style entry (Skills screen, `helper/skills-screen`, 2026-12-10) — the main session numbers it

- **Done:** SK-U1…SK-U6 as Ali OK'd them (picks SL3 · SP2 · SA4 · SC3, "exactly like Claude in everything").
  - SK-U2: the old separate "which skill?" request is gone (archived in `archive/skill-prepick/`). The answering
    model's system prompt lists only each switched-on skill's name + description (`<available_skills>`); it calls
    `read_skill` (name, optional file) when one fits, can read several in one answer; code checks every name and path.
  - SK-U4: `run_code` with a skill's program asks Ali first ("Run the skill's program in the locked box?"); No → not run.
  - SK-U1: a SKILL.md the app saves gets quotes round its name/description only where Claude's strict YAML reader
    needs them (e.g. `description: Answer an RFQ: draft…`), so it loads in Claude; a file already fine stays byte for byte.
  - SK-U5 screen, SK-U6 add menu + one check card (file, folder, drop, made in a chat), SK-U3 chips + "Not this skill".
  - Drops: while the Skills screen is open, a dropped file/folder is checked as a skill (Rust), not attached to the chat.
- **Tests (before → after):** engine skills 6 → 7 (+ HARD shapes 12→18 kinds; 10,000 + held-out 0 wrong, 92–99 %
  different files); skills_ai 7 → 10; desktop skills_chat 4 (old) → 8 (generator 2,500 + 10,000 + held-out 7,076–7,172
  shapes = 71–76 %, 0 wrong; a broken `read_args` was caught); skills_store 5 → 11; code_chat skill test extended;
  vitest 366 → 380 (+ check-card generator 2,500 / 10,000 + held-out); tsc clean. Screenshots light + dark at 1280
  and 390: `docs/img/skills_{list,addmenu,check,page,used,file,made,chip,steps,notthis}_{light,dark}_{1280,390}.png`
  (`scripts/shot_skills.cjs`, all checks OK).
- **Generator fixed openly:** a name made only of digits ("2027") has no letter to make capital, so the "capital
  name" case was valid; the generator now adds a letter first.
- **Not done / for Ali:** (1) steps fold into "✓ N steps" only when the answer used a skill; folding *every* tool
  answer like Claude would hide the maths/file cards one click away, so I left it (Ali's call). (2) "Not this skill"
  remembers only through "Don't use … again", which switches the skill off (no per-question memory). (3) Not tested
  on the real PX13 with a real model: whether the local models call `read_skill` reliably needs a real run
  (`chat_real.rs` style). (4) No phone app yet (Phase 3); 390 px checked in the desktop window. (5) `tests/host.rs`
  fails here only because a shared `CARGO_TARGET_DIR` moves `fake_llama` out of `engine/target/debug` (not this change).
- **Lesson below.**

### Lesson: skills that open only when needed (progressive disclosure) — numbered **Lesson 111** in LESSONS.md

1. **What and why.** Think of a cookbook shelf: you read the spines (titles) and only take down the book you
   need. The AI gets only each skill's name and one-line description (the spines); when one fits, it calls the
   tool `read_skill` (أداة / tool) to open it. Fewer words for the model = faster answers, and it can open two
   books for one question.
2. **Key code** (`app/engine/src/skills.rs`):
   ```rust
   pub fn read_args(args: &Value, on: &[String]) -> Result<(String, Option<String>), String> {
       let said = /* the name, invisible marks dropped, quotes/spaces/case forgiven */;
       let Some(name) = on.iter().find(|n| **n == said).cloned() else {   // only an exact, switched-on name
           return Err(format!("\"{said}\" is not one of Ali's switched-on skills ..."));
       };
       let file = /* "./a.md" → "a.md"; SKILL.md = the instructions */;
       Ok((name, file))                                                  // the store then reads only listed files
   }
   ```
3. **Safety.** A made-up or switched-off name loads nothing; a path like `../../secret` is refused (only files the
   skill folder lists); programs run only in the locked code box and only after Ali presses Allow once; drops,
   zips and folders are size- and count-limited and links are never followed; removing moves to the skills trash.
4. **How it looks:** `docs/img/skills_list_light_1280.png`, `skills_check_dark_390.png`, `skills_chip_light_1280.png`.
5. **Practice for Ali:** make a skill with a description containing `: ` (e.g. "Use when: a client asks for a quote"),
   add it, then open its File tab: see the quotes the app added so Claude can read it too.
6. **Terms:** progressive disclosure / الكشف خطوة بخطوة · tool / أداة · front matter (header) / رأس الملف ·
   check card / كارت الفحص · path traversal / مسار بيهرب برّه الفولدر · sandbox (code box) / صندوق مقفول.

## Drafts + Attune answers progress (live)
Branch `helper/drafts-answers` (from `main` 27b4a64). Updated 2026-12-10.
- Part 1 — support drafts by the laptop's model: engine + checks ✅ (drafts.py, board.py queue, support_desk drafter);
  screen ⏳.
- Part 2 — Attune `ask_model` answered by the laptop's model: engine ✅ (attune_link.rs questions, answerer); Settings list ⏳.
- Tests so far: drafts generator 10,000 + 2 held-out: 0 misses, clean blocked 2.6–3.3 %; pipeline 0 failures; 12 mutants
  caught. Attune answers 10,000 + 2 held-out: 0 failures, 5 of 5 broken versions caught. support_drafts.rs 6 passed.

## Attune link + support helper progress (live)
Branch `helper/attune-support` (from `main` 0616208, main be33604 merged in). Updated 2026-12-10.
- Part 1 — support helper (SU-U1…U5): ✅ built and tested.
- Part 2 — Attune link (AT-U1…U6): ✅ built and tested (Super App side; Attune not changed).
- Tests before → after: vitest 394 → 423 passed (1 skipped); pytest support + probe 11 → 21 passed;
  phonelink 29 passed (incl. the new Attune channel + waiting list); desktop cargo 320 passed, 0 failed (incl. support_desk 4, attune_link 3, connections).

### Support helper + Attune link — entry for the main session to number (2026-12-10, branch `helper/attune-support`)
**Done**
- Support helper (Ali's IN2 + AS2 + DS1): `app/sidecar/support/board.py` is the one place that sorts: `rules.check`
  first (always you → Needs you), no reply needed, an approved answer whose question is exactly the same after cleaning
  (asks Send · Edit · Don't send until 20 OKs with no edit; then by itself only while Gmail sending is allowed and its
  stop switch is off), otherwise a draft (hard → Needs you + Ask Claude). Drag rules: always you never to Answered /
  No reply. DS1 counts raise if they don't add up. `support_desk.rs`: Gmail read only if Connections says reading is
  allowed; every send = Connections' one approval for one exact email (`press_send`, or the new `approve_by_rule` for
  the 20-OK answers) taken once; a failed send goes back to Drafts uncounted (`unsend`). Screen: Features → Support
  helper (3 columns + folded No reply, drag, Move to… for keyboard/phone, chips on a phone-width window, approved answers
  with stop switches); the 08:00 card on the main screen. Shipped in the Windows Python (`pack_python_windows.py`).
- Attune link (W3 + H1 + P1 + A3): `app/phonelink/src/attune.rs` (v1 format, channel `superapp/attune/1` on the same
  paired encrypted link; pairing only on the phone channel; phone waiting list + laptop seen ids), `attune_link.rs`
  (rules: tasks by themselves/ask/off, money ask/off never by itself; receipts read from the OCR amount; sums checked
  when the card is made, when Ali presses Send and before it goes; photo only with the tick; stop switch), wired into
  the app's phone host. Settings → Attune link. Spec: `docs/ATTUNE_LINK.md`.

**Numbers**
| Generator | Days | Failures | Held-out | Shapes | Broken versions caught |
|---|---|---|---|---|---|
| support board (`test_board.py`) | 10,000 (32,414 emails) | 0 | 4 seeds × 10,000: 0 | 60–61 % | 10 of 10 |
| Attune waiting list (`phonelink/tests/attune.rs`) | 10,000 | 0 | 1 seed × 10,000: 0 | 97 % | 2 of 2 |
| Attune laptop side (`tests/attune_link.rs`) | 10,000 | 0 | 1 seed × 10,000: 0 | 100 % | 4 of 4 |
| always-you checker, re-run after 2 fixes | 10,000 + 3 held-out | 0 misses | fresh seed 1110041: 0 misses, 0.3 % extras | 82 % | — |
Unit runs keep 2,500 of each. Checker extras inside the board run: ~1.4 % of safe emails go to Ali (safe direction).

**Found by the generators and fixed (in the shared place)**
- rules.py missed "ازاي اغير الامييل" (letters swapped after Arabic variants) and "3ayez a2fel el aaawnt" (Arabizi
  "close the …"): both now go to Ali; unit tests added. "a2fel el notification" is now an extra (safe direction).
- board.py's greeting rule ate a question's first word ("مساء الخير كيف …" lost "كيف"): removed; greetings are now cut
  only as a leading phrase.
- attune_link.rs refused an over-budget card (left below zero, "-300.00") at Send: `budget_of` now reads a minus on
  `left`; test added.
- Generator fixes said openly: the checker's own generator sometimes asks one of our approved questions word for word
  (not "new"); "827,41" is unclear to the shared money reader (827.41 or 82,741?) so it asks — the reader is right.

**Not done / waiting**
- Gmail's real sign-in (Connections U9) is still not built, so `NoMail` is used: the board shows the example only in
  the preview; in the app it says "Connect Gmail (reading only)". The model drafter is not wired: new questions wait in
  Drafts with "Write a draft with the AI" (opens the Chat). Attune `ask_model` questions are stored, not yet answered.
- The phone app's own copy of the ask card (the phone screen on the agreed page) is not built; the desktop section works
  at 390 px. Attune's side is for the Attune team (`docs/ATTUNE_LINK.md`).
- `scripts/test_pack_python_windows.py::test_real_lock_is_well_formed` fails on main already (fsrs + tzdata pinned in
  requirements.txt with no Windows file in the lock, from 074bd65) — not from this branch.

**Lesson A (LESSONS format) — the support board that knows when it may answer alone**
1. *What and why:* like a new shop assistant: for the first 20 customers with the same question, the owner checks each
   answer; after 20 with no correction the assistant may answer that exact question alone — but anything about money or
   an angry customer always goes to the owner. One correction and the 20 start again.
2. *Key code (board.py):*
   ```python
   v = rules.check(subject, body)             # 1. code first: money/privacy/account/angry
   if v.to_ali: column = "needs_you"           #    nothing after this can change it
   a = answer whose key == key(subject, body)  # 2. exact same question after cleaning
   if may_go_alone(a, card, sending_on):       # ok >= 20, not stopped, sending allowed,
       sent_by = "rule"                        #    and rules.check again (belt and braces)
   if act == "send": a["ok"] += 1              # Ali's OK counts …
   else: a["ok"] = 0                           # … one edit or Don't send resets to 0
   ```
3. *Safety:* money emails can't be answered alone (checked twice); sending still goes through Connections' one
   approval for one exact email; a failed send isn't counted; emails stay in `support.json` on the laptop.
4. *How it looks:* `docs/img/support_board_light_1280.png`, `support_board_dark_390.png`, `support_morning_dark_1280.png`.
5. *Practice:* in `test_board.py`, change `TRUST = 20` to 19 in a copy of board.py and run the mutant test: watch it
   catch the change. Then add one question of your own to `QS` in four forms.
6. *Terms:* trust counter / عدّاد الثقة, exact match / تطابق حرفي, drag and drop / اسحب وافلت, mutation test / اختبار
   نسخة مكسورة, held-out seed / بذرة جديدة ماشافهاش الكود.

**Lesson B (LESSONS format) — sending money numbers to another app safely**
1. *What and why:* like a cashier who adds the receipts before handing the envelope over, and the manager who adds
   them again before signing: the Super App adds every budget's numbers in code, shows them to Ali, and adds them again
   before anything goes to Attune, over the same locked phone line he already paired.
2. *Key code (attune_link.rs):*
   ```rust
   let now = b.receipts.iter().try_fold(b.spent_before, |s, r| s.checked_add(r.1)); // whole piastres
   let left = b.total - now;                         // total − spent now
   if now != b.spent_now || left != b.left { Err(Mismatch { spent_now: now, left }) } // the model fixes it
   // money is never approved by a rule:
   if matches!(m.kind, Kind::Budget | Kind::Receipt) && m.approved_by != Some(ApprovedBy::Ali) { Err("money_needs_ali") }
   ```
3. *Safety:* amounts are integers (no 0.1 + 0.2 mistakes); "1.250" (unclear) is never guessed; the photo stays unless
   ticked; one switch stops everything; only a paired phone gets an answer; each item is delivered once.
4. *How it looks:* `docs/img/attune_link_light_1280.png`, `attune_budget_dark_390.png`, `attune_stopped_dark.png`.
5. *Practice:* write three receipt amounts the way a shop would (one with Arabic digits, one with "ج.م"), call
   `piastres()` on them in a small test, and check the sum by hand.
6. *Terms:* piastre / قرش, integer / رقم صحيح, channel / قناة, idempotent (done once) / بيتعمل مرة واحدة بس, queue /
   طابور, stop switch / مفتاح إيقاف.

## Progress — Tasks 33–36 (live)
Branch `helper/tasks-33-36` (from `main` 74df098). Updated 2026-12-09.
- Task 33 (Attune link options page): ✅ done. `mockups/attune_link_options.html`, 13 options, 0 page errors at 1280/390 light/dark; not published.
- Task 34 (Attune auto-tester probe): ⚠ partly. Runner, script format and report built; 10,000 + held-out 10,000: 0 wrong (85 % shapes). The real emulator/phone run needs the PX13.
- Task 35 (Gmail support agent options page): ✅ done. `mockups/support_agent_options.html`, 9 options, 40-email example adds up, 0 page errors; not published.
- Task 36 ("always goes to Ali" checker): ✅ done. 10,000 + 2 held-out × 10,000: 0 misses, extras 0.1–0.3 %; 50 hand-written: 0 misses, 0 extras.
- Attune repository: not in this session (only SUPER-APP- is reachable), so nothing here reads or changes Attune.

### Task 36 — Support agent: the "always goes to Ali" checker (2026-12-09, branch `helper/tasks-33-36`)
**Status:** ✅ engine built and tested. No sending, no Gmail, no model: plain code that runs **before** any model answer.
**Files:** `app/sidecar/support/rules.py`, `app/sidecar/support/test_rules.py`, `app/sidecar/support/hand_cases.py` (the 50
hand-written emails; an extra file so the test stays readable).

**What it does:** `check(subject, body)` → `to_ali` (yes/no), `reasons` (money · privacy · account · angry) and `evidence`
(the words that decided, so Ali sees why). Steps:
1. Keep only the writer's new words: drop `>` lines and everything from "On … wrote:" / "في … كتب" / "-----Original Message-----";
   cut the signature after a sign-off ("Best regards", "مع تحياتي", "Sent from my iPhone", "--"), **but keep any line in it that
   still asks** (P.S., "also please refund me"). Forwarded mails are kept (they may be the bank's charge message).
2. Clean: direction marks, tatweel, diacritics; أ/إ/آ→ا, ة→ه, ى→ي; Arabic/Persian digits → 0–9; small letters.
3. Look for: English words and phrases, one-letter slips in long key words ("refnd", "subscribtion", "pasword"; real words
   one slip away such as change/curious are never counted), Arabic stems inside words (فلوسي، والاشتراك، بالفيزا) with one slip
   allowed in long ones (بيياناتي), Arabizi (flosy, et5asam, eshterak, 7esaby, akawnt, zbala, 7asbia allah), angry emoji,
   ALL-CAPS shouting, "!!!".
4. "Not angry, just asking", "no complaints", "مش زعلان" are removed before the anger check; "delete a task / reminder"
   is the app working, not privacy.
It leans to safety on purpose: "how much storage" or "the price of tomatoes in my budget" go to Ali (extras), never the reverse.

**Numbers (misses = should go to Ali but didn't; extras = went to Ali but didn't need to):**
| Run | Emails | Should go to Ali | Misses | Extras | Shapes |
|---|---|---|---|---|---|
| first run, 2,500 (before fixes) | 2,500 | 1,828 | 20 | 142 of 672 (21.1 %) | — |
| 10,000, seed 20261209 | 10,000 | 7,487 | **0** | 5 of 2,513 (0.2 %) | 8,155 (82 %) |
| held-out, seed 5150036 (first run found **1 miss**, fixed, re-run) | 10,000 | 7,381 | **0** | 7 of 2,619 (0.3 %) | 8,148 (81 %) |
| fresh held-out, seed 6060036 (after that fix) | 10,000 | 7,364 | **0** | 2 of 2,636 (0.1 %) | 8,165 (82 %) |
| 50 hand-written (first run) | 50 | 32 | 3 | 1 | — |
| 50 hand-written (after fixes) | 50 | 32 | **0** | **0** | — |
Unit test: 2,500 generated (0 misses, extras ≤ 5 %, shapes ≥ 60 %) + the 50 hand-written (0 misses, ≤ 2 extras) every run;
`pytest app/sidecar/support app/attune-test-probe`: 11 passed.

**Broken versions caught (1,500 generated + the 50):** Arabic letters not unified → 4 misses; no Arabizi → 40 misses;
P.S. after the sign-off dropped → 44 misses; quoted older mails counted → 54 extras; "not angry" counted as angry → 73 extras;
no spelling slips → 8 wrong reasons (no miss: those emails had other key words too; the unit test `subscribtion` / `refnd`
catches it directly).

**Fixed openly:**
- Real checker bugs found by the tests: Arabic two-word stems ("حرام عليكم", "حسبي الله") were split into single words, so
  "عليكم" and "ده" alone flagged anger (most of the 21 % extras); "lost my tasks after a new phone" was not "account"; Arabic
  and Arabizi spelling slips ("بيياناتي", "fsahal", "akwant"); the Arabic reply header "في … كتب Attune Support:" was not
  seen as a quote; "2FA" was not read (word started with a digit); "curious" counted as a slip of "furious"; the held-out
  miss "ازاي اغير الايمميل بتاعي" (doubled letter).
- Hand-written misses fixed: "where are my photos stored / uploaded" (privacy), "how do I turn on 2FA", "logged in … all my
  tasks disappeared", "بقالي اسبوع ببعت ومحدش بيرد … مش احترام" (anger). These were fixed after seeing them, so the 50 are no
  longer unseen; the fresh held-out seed above is the unseen check.
- Generator fixes (unrealistic cases, said openly): a spelling slip put a Latin letter inside an Arabic word; Arabic
  spelling variants (ة/ه, ى/ي, أ/ا) were missing, so the letter-unifying step was not really tested; shapes now count the
  per-sentence kind and language (the first count, 53 %, was below the 60 % aim).

**Lesson (LESSONS format, for the main session to number):** — numbered **Lesson 112** in LESSONS.md
1. *What and why:* like a bank teller who must call the manager for any refund, whatever the customer says, this code
   reads each support email first and sends money, privacy, account and angry ones straight to Ali. The AI can't skip it.
2. *Key code:* `v = check(subject, body)` → `if v.to_ali: put it in "Needs you"` with `v.evidence` shown; `new_text()` cuts
   quotes and signatures but keeps lines that still ask; `one_slip()` allows one wrong letter in long key words.
3. *Safety:* a missed money email is the worst mistake, so every doubt goes to Ali (0.1–0.3 % extras is the price);
   nothing is sent; no email leaves the laptop.
4. *How it looks:* the "Always you" card on `mockups/support_agent_options.html` (IN3).
5. *Practice:* write 5 emails of your own (one Arabizi, one with a P.S.) and run `python3 app/sidecar/support/test_rules.py`
   after adding them to `hand_cases.py`.
6. *Terms:* checker / مُراجِع (كود بيراجع), false negative = miss / إيميل فلت, false positive = extra / إيميل زيادة,
   normalise / توحيد الحروف, held-out set / اختبار جديد ماشافهوش الكود قبل كده.

### Task 35 — Options page: Gmail support agent for Attune (2026-12-09, branch `helper/tasks-33-36`)
**Status:** ✅ built and checked; **not published**. File: `mockups/support_agent_options.html` (same builder as Task 33:
`python3 mockups/_phase3_build.py`). English only, light + dark, desktop + phone mock-ups per option.

| Group | Options | Recommended |
|---|---|---|
| IN · inbox look | IN1 one list · IN2 board by kind · IN3 "Needs you" first, the rest folded | **IN3** |
| AS · approved answer before it goes | AS1 always ask · AS2 ask the first 20 times per answer (an edit or "Don't send" resets) · AS3 never ask for exact matches | **AS2** |
| DS · daily summary | DS1 morning card · DS2 email to Ali (a send: one-time OK, only to him) · DS3 inside the morning brief | **DS3** |

**Example day (made-up users, worked out by the builder with `assert`):** 14 answered (approved) + 11 drafts + 9 always-you
(4 money + 2 privacy + 2 account + 1 angry) + 2 hard + 4 no reply = **40**; needs you = 9 + 2 = **11**. Arabic and English
sample emails ("عايز امسح حسابي وكل البيانات" → privacy; "charged twice" → money; "😡 nothing works" → angry).
The page's notes say the order: code check (Task 36) → approved exact match → draft → hard (Ali, then "Ask Claude"); Gmail
read-only first, `gmail.send` only as a separate OK (same as Connections CN4).

**Checks:** Playwright light/dark × 1280/390: 0 page errors, no sideways scroll, 0 clipped labels, 9 checkboxes = 9 note boxes,
a tick + note shows in the bar. **Nothing can be sent from the page:** 0 forms, 0 links, 0 network calls (all buttons are drawings).

### Task 34 — Attune auto-tester: probe (2026-12-09, branch `helper/tasks-33-36`)
**Status:** ⚠ partly. Everything that can be proved without a phone is built and tested; the real run on an emulator or
Ali's phone needs the PX13 (this cloud machine has no KVM and no Android tools). No Attune code read or changed.

**Files:** `app/attune-test-probe/` — `probe.py` (script reader + runner + report + `AdbDevice`), `sample_app.py` (a tiny
made-up Budgets + Tasks app that answers in the real `uiautomator dump` XML format, with planted bugs), `test_probe.py`,
`example_script.txt`, `example_report.md`, `README.md`.

**Driver picked:** Android's own `adb` (AOSP source, Apache-2.0), driven by our own Python (no extra library).
Pinned download: `platform-tools_r37.0.3-win.zip` (Google's repository list, 2026-12-09), 8,188,601 bytes,
SHA-256 `89d108360a3bf2924d3bea837239edaccc22fd6ff5befd3787c4348a9fe4f09d`. **Licence flag:** the ready-made zip is under
Google's *Android SDK licence*, not MIT/Apache, so the app must **download it from Google on Ali's OK** (install = ask first)
and must not ship it. Looked at and not picked: `adbutils` 2.8.9 (MIT; not needed), Maestro and Appium (Apache-2.0; need Java/Node
and a lot more on the laptop).

**Script format (plain words):** one step per line, or `,` / `then` / `.` / `،` between steps; numbered or bulleted lines OK.
`open X` · `tap X` · `type X [in FIELD]` · `go back` · `wait N seconds` · `screenshot` · `check THING says/is/shows VALUE` ·
`THING should be VALUE` · `check the screen shows TEXT`; Egyptian verbs too (افتح · اضغط / دوس · اكتب · ارجع · اتأكد إن الـ … بيقول).
Numbers compare as numbers (1,250 = 1250 = ١٬٢٥٠ = 1,250 EGP). A step it doesn't understand is a failed step, never a guess;
a button it can't find stops the run and the rest is "not run".

**Report:** `report.md` + `report.json` with every step, pass / fail / not run, the screenshot name (`step05_check_the_total…png`),
and "Where it differed: Step 5 “check the total says 1,250”: expected 1,250, the screen said Total: 1,025 EGP".

**Tests (`python3 app/attune-test-probe/test_probe.py`, 7 tests OK):**
- generator: random scripts (1–4 flows of budgets/tasks, 5–7 phrasings per step kind, English + Arabic, 8 separators),
  HARD (extra spaces, capitals, tatweel, emoji, direction marks, Arabic digits, cut-off last line, list marks); 5 app versions
  (works + 4 planted bugs). It works out every step's pass / fail / not run, the expected and the shown number on its own.
- **10,000 (seed 20261209): 0 wrong, 8,472 shapes (85 %). Held-out 10,000 (seed 4242034): 0 wrong, 8,512 shapes (85 %).**
  Unit test keeps 2,500 cases at 0 wrong on every run.
- broken versions caught (400 cases each): numbers compared as words 93 wrong, Arabic digits not read 104, keeps going after a
  missing button 53, guesses unclear steps 17.
- `adb` commands checked with a stand-in (tap, typing with `%s` for spaces and `\&`, back = key 4, `uiautomator dump`); screenshot
  files written; Arabic typing refused with a plain message (adb can't type Arabic).
- **Fixed openly:** 2 real probe bugs found by the generator (the Arabic "الـ screen فيها" check was not understood; a missing
  module name broke the broken-version loader). 1 generator mistake fixed: with the "adds a tenth" bug the true total had 3 decimals
  but the screen shows 2; the probe read the screen correctly, so the generator now compares with what the screen shows.

**Needs the PX13:**
1. Download platform-tools r37.0.3 (asks first; check the SHA-256 above).
2. Emulator speed: Android Studio's emulator needs Windows Hypervisor Platform on and AMD virtualisation (SVM) on in the BIOS;
   measure "script of 11 steps → report" time there.
3. USB phone: Developer options → USB debugging on the Honor phone, then "Allow USB debugging" on the phone; `adb devices` shows it.
4. Arabic typing: `adb input text` can't type Arabic; needs a keyboard helper on the phone (check its licence first; not added).
5. Attune itself: a debug build of Attune with stable button labels or ids; then Ali writes the first real script.

**Lesson (LESSONS format, for the main session to number):** — numbered **Lesson 113** in LESSONS.md
1. *What and why:* like a driving examiner with a checklist ("turn left, stop at the sign, check the mirror"), the probe reads
   Ali's test in plain words, presses the phone's buttons itself, takes a photo after every step, and writes down where the
   app did something different. Ali brings that report to Claude instead of describing the bug from memory.
2. *Key code:* `parse("open Budgets, tap Add, type 250")` → steps; `run(script, AdbDevice(...), out_dir)` → for each step it
   reads the screen (`uiautomator dump`), finds the button by its words, taps its centre (`input tap x y`), saves `screencap`;
   `Report.markdown()` → the table + "Where it differed".
3. *Safety:* it only taps the app under test; it never installs anything by itself (adb is downloaded on Ali's OK, pinned by
   SHA-256); a step it doesn't understand fails instead of guessing; the repo holds no Attune code or data.
4. *How it looks:* `app/attune-test-probe/example_report.md` (11 steps, step 5 failed: expected 1,250, the screen said 1,025).
5. *Practice:* write a 5-line script for the sample app that adds a task and checks it, run the tests, then break the app on
   purpose (`SampleApp(bug="task_lost")`) and read the report.
6. *Terms:* driver / السواق (البرنامج اللي بيتحكم في الموبايل), emulator / محاكي, screenshot / صورة الشاشة,
   test script / سكريبت الاختبار, USB debugging / تصحيح الأخطاء عبر USB.

### Task 33 — Options page: the Attune link (2026-12-09, branch `helper/tasks-33-36`)
**Status:** ✅ built and checked; **not published** (the main session publishes). File: `mockups/attune_link_options.html`,
made by `python3 mockups/_phase3_build.py` from `mockups/_phase3_pages.py` (reuses the page maker of `_phase56_build.py`:
same N5 look, checkbox + code + mock-ups + own note per option, sticky "Copy my picks" bar with select-the-text fallback,
localStorage in try/catch, Auto/Light/Dark buttons). English only.

| Group | Options | Recommended |
|---|---|---|
| W · what goes to Attune | W1 tasks only · W2 + budgets · W3 + receipts from the phone photos · W4 everything, asked each time | **W3** (photo stays on the laptop unless ticked) |
| H · how Attune's agents reach the laptop | H1 the same paired, encrypted link (iroh) · H2 a local Wi-Fi address with a key · H3 both | **H1** (one door, home + away) |
| P · public Attune users | P1 not now · P2 their own laptop with the same pairing · P3 later, paid | **P1** |
| A · who approves | A1 each item asks · A2 a daily batch at 20:00 · A3 rules set once | **A3** (tasks go by the rule, money always asks) |

**Example (made-up, numbers worked out by the builder with `assert`):** 5 tasks; receipts 1,250 + 2,370 + 480 = 4,100 EGP;
budget 12,000, spent 6,200 + 4,100 = 10,300, left 1,700; 5 + 1 + 3 = 9 items (A1 = 9 questions, A3 = 4 money questions).

**Research (in the page's notes):**
- *Without changing Attune now:* a small versioned request format kept in the Super App, one JSON object per item
  `{"v":1,"kind":"task|budget|receipt|ask_model","id","made","body","approved_by":"rule|ali"}`; answers carry the same `id`
  so nothing runs twice. On H1 it rides the paired link as its own channel name (`superapp/attune/1`, next to the phone's
  `superapp/phone/1`), so only paired devices can use it. The Attune team adds it later.
- *Privacy per item:* task (title, date; the source mail/voice stays), budget (name, month, total, spent), receipt (what,
  amount, date; the photo stays, it may show card numbers), agent question (question + answer; models and libraries stay).
- *Laptop off:* items wait in the phone's waiting list (same as U7) and go oldest first, each once; an agent question that
  can't wait gets "your laptop is off; I'll answer when it's back" (or the phone's small model if Ali allows).
- *Public users:* each pairs their own computer by QR; no shared server; nothing reaches Ali's laptop.

**Checks:** Playwright (Chrome) light/dark × 1280/390: 0 page errors, no sideways scroll, 0 clipped labels, 13 checkboxes =
13 note boxes, a tick + note shows in the bar. Attune repository: not reachable in this session; nothing in Attune read or changed.

## HS2 + HS5 progress (live)

Branch `helper/hs2-hs5` (from `helper/pdf-handwriting` 4cde3df). Ali's picks HS2 + HS5, page lines HS-U1..U6, all OK.

- ✅ 1. Read the branch (ink.ts, PdfScreen read loop, sidecar `INK_READ`, mock-up HS2/HS5).
- ✅ 2. Built: one shared state module `app/desktop/src/inkState.ts` decides tag / card / "Turn into text" for every ink; the screen (`PdfScreen.tsx`) and the two UI pieces (`InkTag.tsx`: tag + menu) only draw what it says. Commit 55fc0bf.
- ✅ 3. Tests: vitest 375 passed / 1 skipped → **392 passed / 1 skipped** (+10 state, +7 UI); `tsc --noEmit` clean. Generator 10,000/10,000 (seed 4711) + held-out 10,000/10,000 (seed 8080123), 92 % different shapes; 2,500 per normal run. 7 broken versions all caught (30–153 of 2,500 each). PDF sidecar pytest 25 passed / 5 skipped (same as before; the 5 need the browser engine). No Rust changed, so cargo was not re-run (another session was using the one cargo slot).
- ✅ 4. Screen check `app/desktop/scripts/shot_hs.cjs`: all checks pass, 0 page errors, no sideways scroll; 16 shots `docs/img/hs_{reading,cant,waiting,menu}_{light,dark}_{1280,390}.png`. Commit 9fb5c85.
- ✅ 5. Lesson + handoff entry below.
- ✅ 6. Ali said yes to **Change colour** in the ink menu (as in the mock-up: Change colour · Turn into text · Erase). The Draw tool's 4 colours now live in one place (`DRAW_COLORS` in `ink.ts`); the toolbar and the menu both use it. `recolour()` in `inkState.ts` changes only that ink's colour, and only to one of those 4. Its strokes, `read` and card link stay the same, so it is not read again and keeps its card. It is saved like other ink edits. Tests: vitest 392 → **394 passed** / 1 skipped (+1 state, +1 UI); tsc clean. Generator with a new "colour" event: 10,000/10,000 (seed 4711), held-out 10,000/10,000 (seeds 8080123 and new 9191917), 93 % shapes. 2 more broken versions caught: "colour forgets the reading" 110/2,500, "colour redraws strokes" 1,169/2,500. pytest 25 passed / 5 skipped (new check: red ink keeps strokes, reading and card over close/open). Screen check all pass; new shots `docs/img/hs_colour_{light,dark}_{1280,390}.png` (menu shots updated).

### HS2 + HS5 — handoff entry (for HANDOFF.md; the main session numbers it)

**Done.** The PDF handwriting moments Ali picked (HS2 + HS5, HS-U1..U6), on `helper/hs2-hs5`:
- HS-U1 a grey **Reading…** tag under the ink while it is read; it goes when the Handwritten card appears.
- HS-U2 **Couldn't read · Type it · Try again**. Type it opens an empty card beside the same sentence (the card does not say "read by the AI"; the ink is saved as `read: "typed"`, kept by the sidecar). Try again reads it once more.
- HS-U3 **Waiting for the Photos model · Turn it on**. Turn it on opens Models in the app. While ink waits, the screen looks at the Models desk every 8 s (it loads nothing); when a Photos model has come on since (downloaded, or loaded), the waiting ink is read by itself. A model that is there but won't load is not tried again and again.
- HS-U4 a drawing gets no tag and no card.
- HS-U5 right-click any ink (hold a finger on it on the phone) → **Change colour** (the Draw tool's 4 colours) / **Turn into text** / Erase. Change colour changes only the colour: same strokes, same card, no new reading. Works on drawings, ink it couldn't read, ink from before, and ink whose card was deleted; off while it is being read or has its card. When Ali asks, "not writing" counts as "couldn't read" (he said it is writing).
- HS-U6 the ink never changes (checked in every generator step and in the screen check); reading is the local Photos model only.

**Numbers:** vitest 375 → 394 passed (1 skipped); generator 10,000/10,000 + held-out 10,000/10,000 (two seeds), 93 % shapes; 9/9 broken versions caught; pytest 25 passed / 5 skipped; screen check all pass at 1280/390 × light/dark.

**Not done / open:**
- Not measured on the real PX13 with the real Photos model (no laptop here). The preview plays the answers (`sa_ink_preview` in localStorage, preview only).
- A drawing shows **Reading…** for the 1–3 s it is read: the app can't know it is a drawing before the model says so. Then the tag goes (HS-U4).
- Long-press is wired (550 ms, finger only) but the screen check uses right-click; a real phone test waits for the phone app (Phase 3). Phones also send right-click on a long press.
- No Arabic for the 8 new lines (English first, listed by `arabicLater()`).

**Next:** the main session merges `helper/hs2-hs5` after the full test run and Ali's OK, numbers the lesson, and tests it on the PX13 with the Photos model on and off.

### Lesson — "The small tag under your handwriting" (HS2 + HS5) — numbered **Lesson 114** in LESSONS.md

**1. What we built and why.** Think of a waiter who takes your order: he nods ("got it, I'm on it"), and if the kitchen is closed he tells you, instead of just walking away. Before, the app was silent while the AI read Ali's handwriting, when it couldn't read it, and when the Photos model was off. Now a small tag under the ink says what is happening, and a right-click menu lets Ali ask "turn this into text" on purpose.
The real explanation: every ink has a state (being read, couldn't read, waiting for the model, a drawing, has its card). **One function, `inkView`, decides what to show from that state**, so the tag, the card and the menu can never disagree, on any screen size.

**2. Key code** (`app/desktop/src/inkState.ts`):
```ts
export function inkView(m: Mark, notes: Note[], l?: Live): InkView {
  if (m.kind !== "ink") return { tag: null, card: false, canTurn: false };       // only ink gets a tag
  if (notes.some((n) => n.ink === m.id))                                          // the card is there…
    return { tag: null, card: true, canTurn: false };                             // …so the tag goes (HS-U1)
  if (l?.s === "queued" || l?.s === "reading")
    return { tag: "reading", card: false, canTurn: false };                       // "Reading…"
  if (l?.s === "model_off") return { tag: "model_off", card: false, canTurn: true }; // "Waiting for the Photos model"
  if (l?.s === "failed" || m.read === "cant_read")
    return { tag: "cant_read", card: false, canTurn: true };                      // "Couldn't read · Type it · Try again"
  return { tag: null, card: false, canTurn: true };                               // a drawing: nothing (HS-U4)
}
```
- `m.read` is saved with the PDF (what the model said last time); `l` (live) is only what is happening now.
- The order of the `if`s is the rule: the card wins over everything, then "reading", then the problems.

**3. Safety.**
- *Data:* nothing here changes or deletes ink. Only Erase removes ink (and its card). The generator checks after every step that each ink's strokes are unchanged.
- *Privacy:* the picture of the ink goes only to the AI on the laptop (the Photos model); nothing is sent out.
- *Change colour:* `recolour()` accepts only the Draw tool's 4 colours and only touches that ink's `color`; it keeps `read` and the card link, so a colour change never starts a new reading or makes a second card (the generator checks this after every colour change).
- *Not looping:* ink waiting for the model is not asked again and again; it waits until the Models desk shows a Photos model that wasn't ready before. Busy AI → it waits 5 s, 10 s, 20 s… (at most 6 tries), then says "Couldn't read" with Try again.
- *No wrong claim:* a card Ali typed himself (Type it) does not say "Read from your handwriting by the AI".

**4. How it looks:** `docs/img/hs_colour_light_1280.png` (the menu), `docs/img/hs_reading_light_1280.png`, `hs_cant_light_1280.png`, `hs_waiting_dark_390.png`, `hs_menu_dark_390.png`. Diagram:
```
 write ─► (pause) ─► Reading… ─┬─ text ─────────► Handwritten card (tag goes)
                               ├─ not writing ──► nothing (a drawing)   ◄─ right-click: Turn into text
                               ├─ can't read ───► Couldn't read · Type it · Try again
                               └─ no model ─────► Waiting for the Photos model · Turn it on ─► (model on) ─► Reading…
```

**5. Practice task.** In `tests/inkState.test.ts`, add one more broken version to the `broken` list: an `ask` that does nothing on a drawing (`m.read === "not_writing" ? l : S.ask(l, m, n)`), so Turn into text would not work on an arrow Ali drew as writing. Run `npx vitest run tests/inkState.test.ts` and see the generator catch it. Then undo.

**6. New terms.**
| English | Egyptian Arabic | Meaning |
|---|---|---|
| state | الحالة | where something is now: reading, couldn't read, waiting… |
| single source of truth | مصدر واحد للحقيقة | one place decides; every screen asks it |
| context menu | القايمة اللي بتطلع بالكليك اليمين | the small menu on right-click / long-press |
| long-press | ضغطة طويلة | holding a finger on the screen |
| polling | السؤال كل شوية | asking again every few seconds (here: is the model on?) |
| broken version (mutation) | نسخة مكسورة عن قصد | a wrong copy of the code, to prove the test catches it |

## Progress — PDF handwriting (live)

Branch `helper/pdf-handwriting` (from main 74df098). Updated after every step.

- ✅ 1. Found what exists: handwriting → typed text is already built (Lesson 77): pen strokes join one writing, the Photos model reads it, a "Handwritten" card appears beside the sentence. Tests then: 10,000/10,000 answers cleaned, 10,000/10,000 writings placed.
- ✅ 2. Bug fixed: after closing and reopening a PDF, the app forgot which card came from which ink (the sidecar's `clean_note` / `clean_mark` dropped `ink` and `read`), so it read the same handwriting again and added a second card on every open. Fixed in that one shared check; new test `test_handwriting_link_survives_close_and_open` failed before, passes now. Round-trip generator: 10,000/10,000 (seed 7) + held-out 10,000/10,000 (seed 424242), 72 % shapes; the old code fails it (1,971 and 1,592 of 2,500). Generator fixed openly once: it expected ids longer than 40 letters to stay whole, but the app cuts them to 40 by design. PDF sidecar pytest: 25 passed / 5 skipped (before the fix: 1 failed / 23 passed; the 5 skipped need the browser engine).
- ✅ 2b. Bug fixed: if the AI was busy (a chat answering) or the engine was starting when a note was written, the note was only tried again at the next pen change, so a single note was never read. Now `inkRetryMs` (ink.ts) tries again by itself after 5 s / 15 s, doubling, up to 2 min, 6 times; never for "drawing", "can't read" or "no Photos model". vitest ink 2,500 + 10,000 + held-out seed 90210: 0 wrong; full vitest 375 passed / 1 skipped; tsc clean.
- ✅ 3. Options page made, NOT published: `mockups/pdf_handwriting_options.html` (HS1 quiet as today, **HS2 small tag under the writing (Recommended)**, HS3 card at once, HS4 one line above the page; HS5 extra "Turn into text" on any ink). Checked in a browser: 0 errors, no sideways scroll at 390 and 1280, light + dark, picks kept after reload, Copy my picks works. Shots `docs/img/pdf_hw_options_hs2_*`. Logged in `MOCKUPS.md`. Waiting for Ali's pick; nothing visible built.
- ✅ 4. Lesson 110 written (was 109; renumbered at the merge, main had 109). All 3 commits pushed to `helper/pdf-handwriting`.
## Progress — Tasks 25–32 (live)

Branch `helper/tasks-25-32` (from main 74df098). Updated after every step.

**Moved (coordinator's request):** the helper now works only in the worktree `/home/user/h2532` (local branch
`helper/tasks-25-32-wt`, pushing to `origin/helper/tasks-25-32`). Only helper files were ever committed. In
`/home/user/SUPER-APP-` I removed my `memory_probe.rs` and my one `lib.rs` line. **That checkout is still on branch
`helper/tasks-25-32`** (my first-step mistake), with the main session's uncommitted JS3 changes intact. The main session
should run `git switch claude/main-work-2` there; the helper will not touch that checkout again. (A direct reply to
the coordinator was refused by the permission check, so it's written here.)

| Task | Status | What is happening / latest numbers |
|---|---|---|
| 25 Picture model | ✅ done | Recommended Qwen3-VL-8B (f982a07…): 28/30, Arabic 8/10; 2B 20, 4B 18, InternVL3 16, SmolVLM2 15 |
| 26 Android share | ⚠ partly | code + tests done: 30,000 inboxes 0 wrong, 3/3 broken versions caught; the Kotlin share sheet only testable on the real phone; phone screen not built (needs mock-up) |
| 27 Maths strength | ✅ done | solver 99.53 % / held-out 99.42 % / all-HARD 99.35 %; only (1+a/x)^x at ∞ fails (its own check hangs): fix proposed |
| 28 Calc tools | ✅ done | calc.py + test: 10,000 held-out 0 wrong, shapes 97 %, 5 broken versions caught |
| 29 Wizard options page | ✅ done | mockups/wizard_options.html: IN×4 + WZ×5, real sizes 114.6 GB, 6/6 checks, 0 errors (not published) |
| 30 Memory probe | ✅ done | memory_probe.rs: 40,000 machines incl. held-out 0 wrong, 45/46 shapes, 3 broken versions caught |
| 31 Skills options page | ✅ done | mockups/skills_options.html: 16 options, 7/7 checks, 0 errors at 1280/390 light+dark (not published) |
| 32 Windows sweep | ✅ done | engine/tools/desktop tests compile for Windows (0 errors); Python 31/32 under cp1252 + -X utf8; 1 real bug (WhatsApp zip names, failing test); 3 test rules fixed |

## Task 32 — Windows-only failures, found before the build (`helper/tasks-25-32`, 2026-12-09) — ✅ done

**How it was proven here** (no GitHub run started):
- **Compiling every test for Windows:** `rustup target add x86_64-pc-windows-gnu`, then
  `cargo check --target x86_64-pc-windows-gnu --tests` per crate. A MinGW C compiler had to be installed **in this
  container** (`ring` needs one). For the desktop crate, empty ignored placeholders were made for the folders the
  Windows build adds (`engine*/`, `python/`, `sidecar/`, `../dist`) and removed after.
  - **engine: 0 errors · tools: 0 errors · desktop (src-tauri, all 44 test files): 0 errors.** There are 2 harmless
    Windows-only warnings: an unused `inside` import in `tests/old_copies.rs`, and an unused `site` in
    `tests/speaker_pack.rs`, because their symlink parts are `#[cfg(unix)]`.
- **Python:** every `app/sidecar/**/test_*.py` was run from `app/sidecar` the way CI does (`-I -m unittest discover`),
  under a cp1252 locale made with `localedef -f CP1252 -i en_US`, in the app's own mode (`-X utf8`, which `code_tool::py_cmd` always uses).
  Results are below the table.

**Python sweep** (cp1252 locale + `-X utf8`, 32 test files): **31 pass** after the fixes below.
- `test_chat_export`: only the new Windows-names test fails, on purpose (the bug below).
- `test_library`: failed until its test rule was fixed (below); now OK.
- `test_cards`: an `ImportError` only because `fsrs` was not installed in this box. With the pinned `fsrs 6.3.0`, OK.
- `test_office_pages`: hit the 900 s limit while the machine was shared. Re-run on a quiet machine: **3 tests OK (566 s)**.
- **Said openly:** an earlier sweep **without** `-X utf8` failed `test_files` on Arabic file names. That is an
  emulation artifact: on Linux a cp1252 locale also changes the file-name encoding, but Windows always uses Unicode
  for file names (PEP 529). So only the `-X utf8` sweep counts.
- **Reading:** every desktop / engine test that starts a program, builds a path, sets file rights, makes links, uses
  local time or embeds a file, plus the code it drives. Most Linux-only spots were already handled; see the bottom.

| Place | What happens on Windows | Bug or test rule | Fixed where |
|---|---|---|---|
| `app/sidecar/transcribe/chat_export.py` `safe_unzip` | A WhatsApp export with a document named `Quote? v2.pdf`, `a\|b.jpg`, `say "hi".pdf`, `report.` or `aux.opus`: `open()` refuses the name ("Errno 22"), so the **whole export fails to open** and Ali gets no chat. On Linux the name is written as is. Also, a name with `:` (e.g. `Meeting 10:30.pdf`) is skipped silently on every OS, because the `":" in parts[0]` drive check sees it. | **Real app bug** | **Not fixed (main session).** Failing test added: `test_chat_export.py` `WindowsNames.test_windows_unsafe_names_in_an_export`. It fails here too, on purpose, until fixed. Fix: clean each part with the phone's `safe_file` rule (drop `\/:*?"<>\|` and control characters, trim dots and spaces, add `_` to CON/PRN/AUX/NUL/COM1-9/LPT1-9), apply the drive-letter check only to `X:`-shaped first parts, and keep a map from the original name to the written name, so the chat text still matches its file. |
| `app/sidecar/organizer/test_organizer.py` (10 % of cases) | `os.symlink` needs admin rights or Developer Mode (WinError 1314), so the test crashes. | Test rule (the organizer itself skips links) | **Fixed on this branch:** try/except; that sub-case is skipped where Windows refuses. |
| `app/sidecar/files/test_own_files.py` locked/link check | The same `os.symlink`. | Test rule | **Fixed on this branch:** the link check runs only where a link can be made. |
| `app/sidecar/library/test_library.py` `test_screen_parts` (2 places) | The test starts `library.py` as a child with `sys.executable -I`, **without `-X utf8`**. On Windows (cp1252) the child prints Arabic as cp1252, the parent reads UTF-8, and the test fails with `UnicodeDecodeError: 0xa7`. Reproduced here under cp1252. The app itself is fine: it always starts helpers through `py_cmd`, with `-X utf8`. | Test rule | **Fixed on this branch:** `[sys.executable, "-X", "utf8", "-I", …]`. Passes under cp1252. |
| `app/desktop/src-tauri/tests/chat_exports.rs` `touch -d` | Works on GitHub runners only because Git's `usr\bin` is on PATH. On a plain Windows PC, `touch` doesn't exist. | Test rule (not hit in CI) | Not changed. If it is ever run elsewhere, use `File::set_modified` (std, Rust ≥ 1.75) with the same local time. |
| `app/desktop/src-tauri/tests/speaker_pack.rs` `a_real_recording_gets_its_speakers` | Only runs with `SPK_*` set. On Windows the `site` link is `#[cfg(unix)]`, so the pack has no Python libraries and the run would fail. | Test rule (env-gated, not in CI) | Not changed. On Windows, copy the folder (or point the helper at it) instead of linking. |
| CI step "Put Python and the helpers inside the app" (`windows.yml`) | It runs `& $py -I -m unittest discover -s maths` **without `-X utf8`**, while the app always uses `-X utf8`. Maths passes today. Any other sidecar test added there the same way would read and write pipes and files as cp1252, unlike the app. | Test rule (a trap) | Not changed (workflow = main session). Use `& $py -X utf8 -I -m unittest …`, and add `calc` and `maths/strength` (both pass in this mode). |
| No `.gitattributes` | A Windows checkout with `core.autocrlf=true` turns embedded files (`include_str!` SKILL.md, catalog JSON, `tester_public_key.txt`) into CRLF. `skills::parse` normalises `\r\n`, and JSON doesn't care, so nothing breaks today. | Risk, no bug | Suggest `* text=auto eol=lf` for `*.md *.json *.txt` under `app/`. |
| `app/sidecar/pdf/signing.py` `os.chmod(tmp, 0o600)` | On Windows `chmod` can only set read-only; the key file is protected by the user's AppData folder permissions instead. | Note (same result on a single-user PC) | — |
| `app/sidecar/maths/strength/run.py` (Task 27) | Uses `fork` + `SIGALRM`, so it is a Linux measuring tool. | By design (not in the app or CI) | Said in its docstring. |

**Already handled (checked, no change needed):**
- Python is started as `python` vs `python3` through `code_tool`.
- `-X utf8` is used for every helper (`python_utf8.rs` checks it).
- Preset paths are written with `/` (`catalog.rs` `replace('\\', "/")`).
- The organizer renames on Windows refuse to overwrite, and long paths use `_long()`.
- `codebox/runner.py` doesn't need `resource` on Windows (the Job Object does that job).
- zip slip: `\` is treated as a separator, and `C:` and `/abs` are refused.
- Symlink tests in Rust are `#[cfg(unix)]`.
- `/tmp` appears only in measuring helpers, never in tests or app code; local time is used the same way on both OSes.

**Lesson — "Try Windows before Windows tries you"**
1. *Analogy:* testing the new crane on the yard before sending it to the site. *Real:* we build the tests for Windows
   here (`cargo check --target x86_64-pc-windows-gnu --tests`) and run Python with a Windows code page, so a 40-minute
   CI run isn't the first time we see a Windows problem.
2. *Key code:*
   ```bash
   rustup target add x86_64-pc-windows-gnu
   cargo check --target x86_64-pc-windows-gnu --tests        # every test file must compile for Windows
   LC_ALL=en_US.CP1252 python3 -X utf8 -I -m unittest discover -s library   # Windows-like code page
   ```
3. *Safety:* a Windows-unsafe file name must never stop a whole WhatsApp export from opening; names are cleaned,
   never trusted.
4. *Looks like:* `engine 0 errors · tools 0 errors · desktop 0 errors · Python 31/32 (1 = the known bug)`.
5. *Practice:* add `"Meeting 10:30.pdf"` to the Windows-names test and say what should happen to it.
6. *Terms:* code page / ترميز ويندوز القديم · cross-compile / نبني لنظام تاني · reserved name / اسم محجوز.

## Task 25 — The picture model for "Ask about it" (`helper/tasks-25-32`, 2026-12-10) — ✅ done (research + measure; nothing in the app)

**How it was measured:**
- llama.cpp `3a4d30417d94d6856b60ea3fcf9d4817dd512c58` (9 Dec 2026), built for CPU here.
- `llama-server` with `--mmproj`, 4 threads, `-c 8192`, temperature 0.
- **30 test pictures made for this test (CC0, no outside images)**, by `scripts/picture_model/make_pictures.cjs`
  (Playwright + the app's own IBM Plex fonts):
  - 8 English plates and tags: Liebherr/Tadano plates, a load chart, SWL, WLL, axle load, wire rope, a gauge;
  - 10 Arabic papers: invoice, sign, letter date, quote, delivery note, card, permit, table, VAT, address;
  - 6 mixed: bilingual invoice, receipt, card, quantities to add, road sign, spec sheet;
  - 6 scenes: count trucks / hard hats / cones, crane colour, sign shape, clock.
- Half the questions are in Egyptian Arabic.
- Runner + grader: `scripts/picture_model/run_models.py`. Numbers are compared as numbers (12,000 = ١٢٬٠٠٠), with
  Arabic letter forms folded. Answers and timings: `scripts/picture_model/results.json`; the questions:
  `scripts/picture_model/qa.json`.
- Each model was downloaded pinned to its commit, measured, then **deleted** (nothing on Ali's devices).

| Model (Q4_K_M + mmproj Q8_0) | Licence | Download Q4 / Q8 (+ mmproj) | Peak memory at Q4 (CPU) | Right /30 | EN /8 | **AR /10** | Mixed /6 | Scenes /6 | s / picture (median, CPU) |
|---|---|---|---|---|---|---|---|---|---|
| **Qwen3-VL-8B-Instruct** ⭐ | Apache-2.0 | 5.03 / 8.71 GB (+0.75) | 11.0 GB | **28** | 8 | **8** | 6 | 6 | 36.8 |
| Qwen3-VL-2B-Instruct | Apache-2.0 | 1.11 / 1.83 GB (+0.45) | 5.3 GB | 20 | 7 | 4 | 6 | 3 | 8.7 |
| Qwen3-VL-4B-Instruct | Apache-2.0 | 2.50 / 4.28 GB (+0.45) | 8.7 GB | 18 | 7 | 1 | 6 | 4 | 21.2 |
| InternVL3-2B-Instruct | Apache-2.0 (ggml-org tag; its language part is Qwen2.5, Apache) | 1.12 / 1.89 GB (+0.34) | 3.8 GB | 16 | 7 | 0 | 5 | 4 | 21.4 |
| SmolVLM2-2.2B-Instruct | Apache-2.0 | 1.11 / 1.93 GB (+0.59) | 6.6 GB | 15 | 6 | 0 | 6 | 3 | 31.6 |

**About these numbers:**
- **Memory at Q8** was not measured. Estimate: Q8 file + mmproj + ~2 GB (about 11.5 GB for the 8B).
- **Speeds are CPU-only on this 4-core box.** They were partly shared with other work: 2B, 4B and 8B ran on a quiet
  machine; SmolVLM2 and InternVL3 did not. On the PX13's GPU they will be several times faster; measure there.

**Recommended: Qwen3-VL-8B-Instruct.** It is the only one that reads Arabic papers well (8/10, against 4/10 for the
next best), and it got every English plate, every mixed paper and every scene right.
- **Repo** `Qwen/Qwen3-VL-8B-Instruct-GGUF`, **commit `f982a07559d4a2f6c8744d840bf6fccab30eea96`**.
- **Files:** `Qwen3VL-8B-Instruct-Q4_K_M.gguf` (5,027,784,800 bytes) + `mmproj-Qwen3VL-8B-Instruct-Q8_0.gguf` (752,289,728 bytes).
- About 5.8 GB on disk and 11 GB in memory: small beside the 96 GB plan, so it can stay loaded next to the brain.
- **Its 2 misses:** the sign "ممنوع الوقوف" (answered "فوقا"), and the phone ٠١٠٠٢٣٤٥٦٧٨ (one digit dropped).
  - **Rule for the app:** a phone number, an amount or a permit number read from a picture is shown to Ali as
    "read from the picture, check it", and amounts go through the calc checker (CLAUDE.md AI1).

**Not measured, said openly:**
- The app's own brain (B3 Qwen3.8-Flash-Next + vision, 84.5 GB) and Qwen4-35B-A3B + vision already read pictures, but
  they are too big for this box. On the PX13, run the same 30 pictures through them (`run_models.py` with their files).
  If the brain matches the 8B, "Ask about it" needs no extra model.
- Gemma 3 4B was left out: custom "Gemma" licence. Qwen2.5-VL-3B was left out: its original licence is Qwen Research,
  even though the ggml-org copy is tagged Apache.

**Fixed in the measuring tools (said openly):**
- The grader first wanted digits only, so InternVL3's right answers "three yellow hats" and "five traffic cones" were
  marked wrong. Number words (English and Arabic, up to 10) now count, and all saved answers were re-graded
  (InternVL3 14 → 16; no other model changed).
- The first timings were taken while the machine was shared (66 s/picture for 2B); the 2B was re-timed on the quiet
  machine (8.7 s).

**Lesson — "Test the model on your own kind of pictures"**
1. *Analogy:* hiring a driver: you test him on your own crane, on your own site, not on a brochure.
   *Real:* scores on public tests don't say how a model reads an Egyptian invoice with Eastern digits, so we made 30 of
   Ali's kinds of pictures with known answers.
2. *Key code:*
   ```python
   def ok(answer, need):
       a = norm(answer)                       # ٣١٣٬٧٤٥٫١٠ → 313745.10, أ/ا folded
       nums = [float(x) for x in re.findall(r"\d+(?:\.\d+)?", a)]
       return all(float(t) in nums if t.replace(".", "").isdigit() else t in a for t in need)
   ```
3. *Safety:* nothing was downloaded to Ali's devices; every model was deleted after its test; numbers read from a
   picture are always shown as "check it".
4. *Looks like:* 8B → "شركة النيل للرافعات" ✓ · "15 December 2026" ✓ · "0102345678" ✗ (a digit dropped).
5. *Practice:* add a picture of a real crane plate to `make_pictures.cjs` with its question and answer.
6. *Terms:* vision model / موديل بيشوف الصور · mmproj / الجزء اللي بيقرا الصورة · ground truth / الإجابة الصح المعروفة.

## Task 26 — Phone: Android "Share › Super App" (`helper/tasks-25-32`, 2026-12-09) — ⚠ code + tests done; the phone part is untried

**What Ali gets:** in WhatsApp, Gallery or Files, Share → **Super App**, for one or many photos or PDFs. The app opens
and the items land in the **same waiting list** as "+ Pick a file" and the photo sheet:
- photos as one batch with the site + choice, through `PhoneCore::add_photos`;
- PDFs and files one by one, through `PhoneCore::add_file`.
These are the very calls `mobile_photos` / `mobile_file` make, with no copy of their rules.

**No ready-made plugin allowed:** `tauri-plugin-sharetarget` 0.1.6 (the only Tauri share-target plugin) is
**GPL-2.0-or-later**, so it was not used. `tauri-plugin-intent` 0.1.0 (MIT/Apache) is a 450-download
single-person crate, so it was used as an idea only. We wrote a small plugin of our own, laid out exactly like
`tauri-plugin-barcode-scanner` 2.5.3 (Apache/MIT), which the app already uses.

**Files** (all in `app/mobile/src-tauri/`):
- `share-in/`: the plugin crate (`tauri =2.13.0`, `tauri-plugin =2.8.0` build), with `android/`:
  - `AndroidManifest.xml`: `ShareInActivity` with SEND and SEND_MULTIPLE filters for `image/*` and `application/pdf`;
  - `ShareInActivity.kt`: copies each item into `files/shared_in/`. Only `content://` items are taken (never
    `file://`, so another app can't make us copy our own private files). At most 60 items, counted while copying, and
    each stops at 22 MB. `.part` → `.bin`, then the `.json` last;
  - `ShareInPlugin.kt`: tells Rust the folder, so no path is guessed.
- `src/share_in.rs`: `list`, `take`, `remove`, `sweep`, `valid_id`, `kind_of`.
  - Ids must be digits-digits, so a screen can never reach outside the inbox.
  - Everything is checked **before** anything is added: a refusal adds nothing and removes nothing.
  - Added items leave the inbox. Ali's originals in WhatsApp / Gallery / Files are never touched.
- `src/lib.rs`: the plugin is registered, plus 3 commands: `mobile_shared` (the list), `mobile_shared_take`
  (ids, site, choice) and `mobile_shared_drop` ("Don't add").
- `Cargo.toml`: the plugin path dependency, and `tempfile =3.27.0` (the same version as the desktop lock) for tests.
  `Cargo.lock` and `gen/schemas` were regenerated by the build.
- `tests/share_in.rs`: a generator of inboxes. Names are hostile: `../../`, `C:\…`, `CON.pdf`, a right-to-left trick,
  300 characters, empty. Sizes include 0, exactly 22 MB and 22 MB + 1 (sparse files). It also adds missing `.bin`,
  broken `.json`, "too_big", leftover `.part`, a "more than 60" note, bad ids (`../guard`, duplicates, unknown), and
  61 photos at once.
  - **Checked:** the list; the same waiting list (kinds, the core's clean names, exact bytes, one photo batch with
    site + choice); a refusal changes nothing; no file outside the inbox or the app folder is ever touched.

**Numbers:**
- 2,500-inbox sample: **0 wrong** (first run).
- **Broken versions caught, 3/3:** the 22 MB limit off by one byte; added items left in the inbox; ids with 4+ digits
  after the dash allowed.
- **10,000 normal: 0 wrong (19 shapes) · 10,000 HARD: 0 wrong (23 shapes) · held-out HARD 0xA11_2026: 0 wrong (23 shapes)**
  (`cargo test --test share_in -- --ignored`, 442 s).

**Only on the real phone (said plainly):**
- the Kotlin side was not compiled or run here (no Android SDK in this box);
- whether WhatsApp, Gallery and Files show "Super App" in their share sheet;
- the content:// reading, and sharing while the app is already open;
- Tauri's Android build picking up the plugin's manifest (the barcode plugin works the same way).

**Not done (outside this task's files):** the phone screen. `MobileApp.tsx` needs a small "Shared with Super App" sheet
that calls `mobile_shared` when the app comes to the front, shows the photo sheet (site + choice) for photos or one
"Add" for PDFs, then `mobile_shared_take` / `mobile_shared_drop`. Build it after Ali sees the screen (mock-up first).

**Lesson — "A door that only opens inward"** — numbered **Lesson 115** in LESSONS.md
1. *Analogy:* a post box. Anyone can drop a letter in, but nobody outside can reach in and take one out.
   *Real:* other apps hand us a `content://` item. We copy it into our own folder; we never take a path we're given.
2. *Key code:*
   ```kotlin
   val all = uris(i).filter { it.scheme == "content" }   // never file:// (our private files stay private)
   all.take(MAX_ITEMS).forEachIndexed { k, uri -> copy(uri, dir, "$stamp-$k") }
   if (n > MAX_BYTES) { tooBig = true; break }           // counted while copying, never trusting the size given
   ```
3. *Safety:* ids are digits only, so there is no `../`; everything is checked before anything is added; Ali's
   originals are never changed.
4. *Looks like:* WhatsApp → Share → Super App → "Add 3 photos to Port Said?" → the waiting list.
5. *Practice:* add `"audio/*"` to the manifest and say where a voice note should then go (`add_voice`).
6. *Terms:* share sheet / قائمة المشاركة · intent / طلب من تطبيق لتطبيق · inbox / صندوق الوارد.

## Task 27 — Maths strength test (`helper/tasks-25-32`, 2026-12-09) — ✅ done (measure only; `solver.py` unchanged)

**Files** (all in `app/sidecar/maths/strength/`):
- `gen.py`: the question maker;
- `grade.py`: the grader;
- `run.py`: the runner, `python3 -I run.py <seed> <n> [hard_share] [workers]`;
- `test_strength.py`: the key check, run from `app/sidecar` with
  `python3 -I -m unittest discover -s maths/strength -p "test_*.py"` (3 tests, 3.9 s).

**The generator:** 10,000 problems, 2,000 per level: 1 easy, 2 school, 3 thanaweya, 4 first-year university,
5 very hard.
- **52 kinds:** linear, quadratic (also irrational/complex roots), cubic, quartic, quintic (no exact formula →
  must say "approximate"), 2×2 / 3×3 systems (with fractions at level 4+), derivatives, n-th derivatives, integrals,
  definite integrals, limits, det up to 4×4, inverse up to 3×3, evaluate.
- **Word problems** in English and Egyptian Arabic from Ali's work, sometimes with Eastern digits: crane days + transport,
  14 % VAT back-calculation, cranes + trailers per day (a system), a yard's width from its area.
- **Answers built backwards** (roots first, then the equation). Each key is checked by a separate method (mpmath at
  50 digits, exact fractions), never by SymPy: **2,500 keys checked, 0 wrong**.
- **HARD dressing** of the request: ², `**`, −, ×, Eastern digits, extra spaces. A test proves the dressing never
  changes the maths.

**Results** (the solver as it is, 10 s limit per problem like the app):

| Run | Right | L1 | L2 | L3 | L4 | L5 |
|---|---|---|---|---|---|---|
| seed 1, 30 % HARD | **9,953 / 10,000 (99.53 %)** | 100 % | 100 % | 100 % | 97.7 % | 100 % |
| **held-out 9090909**, 30 % HARD | **9,942 / 10,000 (99.42 %)** | 100 % | 100 % | 100 % | 97.1 % | 100 % |
| seed 31337, 100 % HARD | **9,935 / 10,000 (99.35 %)** | 100 % | 100 % | 100 % | 96.8 % | 100 % |

**The only kind that fails** is `lim (1 + a/x)^x, x → ∞` (answer eᵃ). It fails every time and is stopped by the
10 s limit ("too_slow"). That is 47 + 58 + 65 cases.

- **The cause** (`solver.py` line 315): SymPy finds the limit in 0.01 s. The solver's own check then puts the exact
  whole number 10⁸ into the expression, so SymPy tries to compute (1 + 1/10⁸)^(10⁸) as an exact fraction, which never
  ends.
- **Proposed fix** (for the main session): put in a decimal number instead,
  `_num(f, {x: (1 if at == sp.oo else -1) * sp.Float(10**8, 30)})`. Measured: the check takes 0.00 s and gives
  2.71828181… vs e = 2.71828183… (inside its 1e-5 tolerance).
- **Add as a test:** `{"op":"limit","expr":"(1 + 1/x)^x","var":"x","at":"oo"}` → `E` in under 10 s.

**Found and fixed in the measuring tools (said openly):**
- The generator wrote an all-zero polynomial as "-" (2 cases).
- The runner's 10 s alarm was caught inside the solver and reported as "failed", not "too slow"; the label is now honest.

**Not measured here:** the local AI models reading the word problems into requests. The `text` of every problem is
kept for that run on the PX13 (PLAN's strength test, "with and without tools").
`run.py` uses `fork` + `SIGALRM`, so it is a Linux measuring tool; the unit test is portable.

**Lesson — "A test whose answers are built backwards"** — numbered **Lesson 116** in LESSONS.md
1. *Analogy:* to test a scale, put a 5 kg weight on it you already know. *Real:* choose the roots, then build the
   equation, so the right answer is known before the solver sees it.
2. *Key code:*
   ```python
   roots = [Fr(rng.randint(-9, 9)) for _ in range(deg)]       # the answer first
   coeffs = poly_from_roots(roots)                             # then the question
   expr = f"{poly_text(coeffs, x)} = 0"
   # key check (not SymPy): put each root back with mpmath
   ```
3. *Safety:* each problem runs with a 10 s limit, so a runaway limit can't freeze the app.
4. *Looks like:* `level 4: 1953/2000 (97.7%) · lim_e 0/47 · too_slow`.
5. *Practice:* run `python3 -I run.py 5 200` and find the one failing kind.
6. *Terms:* held-out set / مجموعة اختبار جديدة · timeout / مهلة · exact fraction / كسر دقيق.

## Task 29 — Options page: installer + 3-screen first-run wizard (`helper/tasks-25-32`, 2026-12-09) — ✅ done (not published)

**File:** `mockups/wizard_options.html`. Same page rules and look as the Skills page: English only, light + dark,
1280 + 390, a checkbox and a note box per option, and a "Copy my picks" bar. **Not published.**

**Note for the main session:** Ali already picked W4 on 2026-12-06 (W-U1–W-U5), and it was built (Lesson 58). This page
keeps W4's rules in every option: the Arabic model first, the guided MyASUS step, and nothing downloads before a tap.
It adds what Task 29 asks for: the phone link, where the files live, and today's sizes (brain B3 + the Libraries,
voice-note and scan models). It is a fresh look, not a reversal; show it only if that is useful.

| Question | Options | Recommended |
|---|---|---|
| IN · installer | IN1 one click · IN2 classic Next/Next · IN3 one click + "which drive for the models" · IN4 portable | **IN3**: the models (114.6 GB) are the only big choice |
| WZ · the 3 screens | WZ1 classic · WZ2 one checklist page · WZ3 3 screens with a step bar · WZ4 talk-through chat · WZ5 express | **WZ3**: W4 + "where am I / what is left" |

**Real numbers** (from `app/engine/catalog`, in bytes):
- The recommended set totals **114,587,797,636 B = 114.6 GB**. The Arabic-first part is 25.1 GB
  (Jais 22.4 + Qwen3-ASR 2.5 + e5 0.1 + OCR 0.1). Then the brain 84.5 + embedding 4.3 + reranker 0.6.
- Disk needed with 10 % room = 126.0 GB (the `hardware.rs need_for` rule).
- PX13: 128 GB memory (needs 96), Radeon 8060S, GPU target 64 GB.

**Sample** (labelled on the page): the GPU memory reading (4 GB), free disk (612 GB), the internet speed (100 Mbit/s),
drive letters and folders. At 100 Mbit/s: Arabic chat after ≈ 34 min, everything after ≈ 2 h 33 min. The earlier
"≈ 15 min" (W-U4) holds only at ~200 Mbit/s, so this page shows the computed number.

**Checks:**
- **Self-checks 6/6 ✓:** the sums, Arabic-first + the rest = total, the download-time formula, disk = models + 10 %,
  one Recommended per question, and a checkbox + note on every option.
- **Playwright:** 0 errors, no sideways scroll, 9 checkboxes and 9 notes, and picks are kept after a reload, at 1280
  and 390, light and dark.
- **Fixed after looking at the screenshots:** "✓." became "✓"; "0 min" became "< 1 min"; the phone step bar got short
  labels.

## Task 31 — Options page: the "Skills" screen (`helper/tasks-25-32`, 2026-12-09) — ✅ done (not published)

**File:** `mockups/skills_options.html`. It reuses the look, `initPicks`, `optHTML`, `win` and `phone` from
`connect_options.html`. English only; light + dark; desktop 1280 + phone 390. Each option has a checkbox and a note
box, and a sticky "Copy my picks" bar has a select-the-text fallback. Picks are kept in localStorage inside try/catch.
**Not published: the main session publishes.**

Read first: `app/engine/src/skills.rs`. Skills are Claude-format `SKILL.md` files (name + description header). The
app picks one by itself only when one clearly fits, and never runs a skill's scripts without asking.

Sample skills from Ali's work (the counts are **Example**):

| Skill | Uses |
|---|---|
| crane-quotation | 38 |
| load-chart-check | 27 |
| rfq-reply | 19 |
| pdf-fill-forms (has `fill.py` → asks first) | 14 |
| site-photo-report | 9 |
| turkish-practice (switched off) | 5 |
| **Total** | **112** |

| Question | Options | Recommended |
|---|---|---|
| SL · the list | SL1 cards · SL2 table · SL3 grouped cards (Work / Papers / Learning) · SL4 most used with bars | **SL3**: find a skill by the kind of job, with its switch right there |
| SP · one skill's page | SP1 simple · SP2 tabs About / Used in / File · SP3 words beside the file · SP4 use over time | **SP2**: plain words first, the file one press away |
| SA · Add skill | SA1 file button · SA2 drop · SA3 "Make this a skill" from a chat · SA4 all three in one menu | **SA4**: one place, the same check card every time |
| SC · chat shows the skill | SC1 chip · SC2 "Using …" then chip · SC3 chip + "Not this skill" · SC4 only in "How this was made" | **SC3**: the app picks by itself, so Ali needs a one-press "no" |

**The page checks itself (7/7 ✓):**
- every name passes the `skills.rs valid_name` rule, and every description is 1–1,024 characters;
- the uses add up (38 + 27 + 19 + 14 + 9 + 5 = 112);
- the quote sum is right: 275,215.00 + VAT 38,530.10 = 313,745.10 EGP (the same quote as the connections page);
- there is exactly one Recommended per question;
- every option has a checkbox and a note.

**Playwright (1280 and 390 px, light and dark):**
- 0 page errors, no sideways scroll, 16 checkboxes and 16 notes;
- the picks bar shows "SL3: note" and "SC3", and the ticks are kept after a reload.

## Task 30 — Memory probe, the deciding part (`helper/tasks-25-32`, 2026-12-09) — ✅ done

**Files:** `app/engine/src/memory_probe.rs` (+ `pub mod memory_probe;` in `app/engine/src/lib.rs`),
`app/engine/tests/memory_probe.rs`. It reuses `hardware::Hw` (`Machine::from_hw`), `hardware::GPU_TARGET_GB` and
`probe::ProbeResult`/`Strategy` (`Measured::from_probe`). Nothing was run on Ali's PC.

**What it decides:**
- **Inputs:** what the probe measured per way (loaded, stable, tok/s, the driver's single-process cap).
- **Order:** teams in Ali's order of preference, then ways in the order ROCm whole → Vulkan whole → split
  (`n-cpu-moe`) → one engine per model. It returns the first (team, way) that both worked and fits.
- **Output:** the exact llama-server settings per model: `n-gpu-layers 999`, `ctx-size`, `n-cpu-moe N` on the
  biggest MoE models first, and a process number for "one engine per model".
- **"Fits?" rule, in whole MiB:**
  - safety margin = max(2 GiB, 5 % of the team's need);
  - Windows keeps 16 GiB of normal memory;
  - a split moves whole expert layers (it rounds up), and moved + margin must fit in the normal memory left.
- **When nothing fits,** one plain line for Ali:
  - "pick a smaller team" when the RAM is too small;
  - otherwise "MyASUS → Memory allocated to GPU → X GB", when another setting would let a team fit with the
    measured ways (`better_setting`, 64 GB tried first);
  - otherwise "the app tests again after the next driver update".
- MODELS.md ways 2 (smaller dedicated) and 5 (Linux) need Ali's hands, so they are only ever advice.

**A finding for Ali and the main session (from the code, real PX13 numbers still needed):**
- If ROCm does not load and Vulkan's cap is ~60 GB, then **96 GB for the GPU is worse than 64 GB**: 128 − 96 − 16 leaves
  only 16 GB of normal memory for the split, and no team fits.
- At 64 GB, Team B (Flash-Next IQ4_XS + search, 96.5 GB) fits as a split: 55.2 GB on the GPU and ~41.3 GB of expert
  layers in RAM. Team P (with Jais resident) does not.
- The expert-layer sizes are **estimates** (≈ 90 % of an MoE file), marked in `teams_from_models_md()`. The probe should
  read the real tensor sizes from the GGUF before this runs on the PX13.

**Numbers:**

| Run | Wrong | Shapes |
|---|---|---|
| 10,000 normal (seed 11) | 0 | 22 |
| 10,000 HARD (seed 12) | 0 | 23 |
| held-out normal 0xC0FFEE_2026 | 0 | 22 |
| held-out HARD 0xBEEF_3030 | 0 | 22 |
| all together | 0 / 40,000 | **45 of 46 (97 %)** |
| every-run sample (2 × 2,500) | 0 | 40 of 46 |

- **The reference rule** in the test is separate: it adds in u128 and moves layers one at a time.
- **HARD mode:** teams exactly on the edge (need + margin = room, ±1 MiB); NaN, 0, −1 and ∞ speeds; cap 0; a GPU
  share ≥ RAM; empty teams; wrong expert numbers.
- **Broken versions caught** (of 2,500 cases): no safety margin → 110 wrong; Windows' 16 GB forgotten → 90; ways in the
  wrong order → 136.
- **Found and fixed:** a catalog with expert layers bigger than the file made the split plan subtract below zero
  (a panic in a debug build). Now it refuses: "the catalog numbers are wrong".
- **Said openly:**
  - My first hand-written test expectations were wrong twice (Team C instead of Team B at 64 GB; ROCm "whole" when the
    team-first order picks Team P split). The code was right; the tests were corrected.
  - The first shape count (70) included impossible shapes and was corrected to 46.
  - A generator bug (room 0 → subtract below zero) was fixed in the generator.

**Not done:** the desktop does not call `decide` yet; the probe that measures the caps on the PX13 is the main
session's step (Phase 1, on the real laptop).

**Lesson — "Try the ways in order, keep the first that fits"** — numbered **Lesson 117** in LESSONS.md
1. *Analogy:* moving furniture into a flat: try the big lift; if it is too small, take the sofa apart (split) and
   carry the pieces up the stairs; leave a little room so the door still closes (margin).
2. *Key code:*
   ```rust
   for t in teams {                    // strongest team first
       for w in order {                // ROCm → Vulkan → split → one engine per model
           if let Some(m) = measured.iter().find(|m| m.way == *w) {   // only ways really measured
               if let Ok(p) = fits(machine, t, m, rules) { return Decision::Pick(p); }
           }
       }
   }
   ```
3. *Safety:* never picks a way that wasn't measured; keeps 16 GB for Windows plus a margin; refuses wrong catalog
   numbers; the advice to change the GPU setting is a guided step, never automatic.
4. *Looks like:* "Team B (absolute max): 55.2 GB on the graphics chip and 41.3 GB in normal memory (split…)."
5. *Practice:* change `MIN_MARGIN_MB` to 0 and run `cargo test --test memory_probe`: see the broken version caught.
6. *Terms:* safety margin / هامش أمان · cap / سقف · split / تقسيم · expert layer / طبقة خبراء · fallback / بديل.

## Task 28 — Calc tools: units, dates, money (`helper/tasks-25-32`, 2026-12-09) — ✅ done

**Files:** `app/sidecar/calc/calc.py` (the helpers), `app/sidecar/calc/test_calc.py` (generator + unit tests). No new library
(Python's own `fractions`, `decimal`, `datetime`; holidays = the app's one list).

**What the model can call** (all exact: Fractions for units, Decimal for money; a float passed in is refused):
- `convert(5, "t", "kg")`; units t, kg, kN, m, ft, bar, psi, kW, hp, L, gal (+ mm, cm, in, kPa, MPa, PS, m3, imp gal).
  Each unit comes from its legal definition (ft = 0.3048 m, lbf = 4.4482216152605 N, US gal = 3.785411784 L).
  t ↔ kN uses standard gravity 9.80665 and the answer says so. "hp"/"حصان" = mechanical hp; metric is "PS".
- `add_working_days`, `working_days_between`, `add_period`, `crane_age`. Weekend Friday + Saturday; holidays from
  `app/sidecar/automation/egypt_holidays_2026_2032.json`, which is the copy of `app/tools/src/hijri.rs egypt_holidays`
  kept equal by `app/tools/tests/holidays_for_python.rs` (one shared place). Outside 2026–2032 the answer says
  only the weekend was used.
- `vat`, `from_gross`, `money_expr`, `egp`: EGP to the piaster, half-up, VAT 14 %.
- `ask(text, today)`: one door for Ali's words (English, Egyptian/formal Arabic, mixed; Western/Eastern digits,
  `٫` `٬`, number words like "twenty-five" / "خمسة وعشرين"). Unknown → `{"kind": "unknown"}`, never a guess.

**Numbers (10,000 generated questions, 8 kinds × 51 phrasings × number/date/money forms):**

| Run | Wrong | Shapes |
|---|---|---|
| first run, seed 1, easy | 357 / 3,000 | — |
| after fixes, seed 1, easy | 0 / 10,000 | 791/792 easy shapes |
| seed 2, 100 % HARD | 62 → 0 / 10,000 | — |
| seed 424242, 40 % hard | 4 → 0 / 10,000 | 1,537/1,584 (97 %) |
| **held-out 8080808** (run once after the fixes), 40 % hard | **0 / 10,000** | 1,538/1,584 (97 %) |
| **held-out 8080809**, 100 % hard | **0 / 10,000** | — |
| unit test (`python -I -m unittest discover -s calc`) | 2,500 sample: 0 wrong, shapes ≥ 60 % | 4 tests OK, 2.4 s |

**Broken versions caught** (10,000 cases each): psi rounded to 6,895 Pa → 134 wrong; half-even VAT rounding → 4 wrong
(+ the hand-checked 0.75 EGP case); Saturday + Sunday weekend → 1,260; start day counted → 333; US gallon = imperial → 90.

**Real bugs the generator found (fixed in calc.py, not in the test):** "kilo newton" was read as "kilo" (kg);
"100 psi in bar" read "in" as inches; "m3 in L" read "in" as inches because "m3" ends in a digit; "add 14% VAT to"
(cut off) took the rate 14 as the amount; "working days from 2028-12-08 to" (cut off) was summed as 2028−12−08;
"خصم 10%" and "أيام العمل" (with ال) were not understood.
**Generator fixes (said openly):** a number word was glued to a unit ("fiftymetric hp"), and "cut-off text" emptied a
slot in the middle of a sentence; now the text really ends where the cut is.

**Not done:** the desktop does not call `calc` yet (the main session wires it as a tool); the Windows build runs only
`maths` tests on the packed Python — add `& $py -I -m unittest discover -s calc -p "test_*.py"` there.

**Lesson (LESSONS format) — "A calculator that never guesses"** — numbered **Lesson 118** in LESSONS.md
1. *Analogy:* a shop scale. The seller may chat, but the price comes from the scale. The AI talks; `calc.py` weighs.
   *Real:* floats can't hold 0.1 exactly, so money is `Decimal` and units are `Fraction` (a/b, exact).
2. *Key code:*
   ```python
   def vat(net, rate=Decimal("0.14")):
       n = piasters(money(net))          # "12,500" / "١٢٬٥٠٠" -> Decimal, rounded to the piaster
       v = piasters(n * rate)            # half-up, like an invoice
       return {"net": n, "vat": v, "gross": n + v}   # gross is a sum, never re-rounded
   ```
3. *Safety:* a float is refused (TypeError); an unclear question returns "unknown"; dates outside the holiday list say so.
4. *Looks like:* `"VAT on 12,500 EGP" → Net 12,500.00 EGP + VAT 14 % 1,750.00 EGP = 14,250.00 EGP`.
5. *Practice:* ask `calc.ask("50 t to kN", date.today())` and check 50 × 9.80665 = 490.3325 by hand.
6. *Terms:* exact / دقيق بالظبط · rounding half-up / التقريب لفوق من النص · working day / يوم عمل · unit / وحدة.

## Tasks 37–47 (Phases 5 and 6) — done by the main session, 2026-12-09 (branch `ccr-21df769a-tg6aii`)

**Status:** Ali asked the main session to finish these, so the helper should **not** redo them. Engines built and tested;
pages published and waiting for Ali's picks (links in `MOCKUPS.md`).

| Task | What | Numbers |
|---|---|---|
| 38 | `app/sidecar/automation/` rule format, checker, dry run, Egypt working-day clock, run + undo | 10,000 + held-out 3030303: 0 wrong, 66 shapes; 3 broken versions caught |
| 42 | `app/sidecar/organizer/` plan → apply (log first, never overwrite) → undo (SHA-256) | 10,000 + held-out 6060061: 0 wrong, ~300 shapes; 3 broken versions caught |
| 44 | `app/sidecar/pdf/seal.py` per-page seal + HMAC chained trail (pypdf 6.17.0) | docs and trail 10,000 + held-out 7700123: 0 wrong, 59 shapes |
| 45 | `app/sidecar/design/cutlist.py` units → parts → sheets + banding, CSV + Excel with formulas | 10,000 + held-out 9090017: 0 wrong, 70/72 shapes |
| 46 | `app/sidecar/learn/cards.py` FSRS (py-fsrs 6.3.0, MIT) + SQLite + Cairo time (tzdata) | 10,000 study days + held-out 5150001: 0 wrong, 24/24 shapes |
| 37, 39, 40, 41, 43, 47 | options pages, built by `mockups/_phase56_build.py` from `mockups/_phase56_pages.py` | 0 page errors, no overflow at 390 / 1280 px, light + dark |

**Legal note (Task 44):** in Egypt, fully binding e-signatures go through licensed providers. The seal proves a file
changed after signing; it does not prove who signed. Say this on the screen when it is built.

**Licence note (Task 47):** FFmpeg is LGPL, or GPL once x264 is included. Our rules allow only MIT/Apache/BSD inside the
app. An LGPL-only FFmpeg shipped as a separate, replaceable program is allowed for a paid app if its licence and source
offer ship with it, but it can't use x264. Recommended V1 needs no FFmpeg: Windows' own Media Foundation (H.264/AAC
encoders come with Windows) + WebCodecs in the app's web view. **Ali decided VI4-N (2026-12-09): no FFmpeg at all.**

## Task 23 — Connections options page (`helper/connect-options`, 2026-12-08)

**Status:** built and checked; **not published** (the main session publishes). File: `mockups/connect_options.html` (English only, light + dark, desktop 1280 + phone 390). Three groups, 12 options, each with checkbox + note; one sticky "Copy my picks" bar.

**AP · Which apps first (tick the ones Ali uses).** Each card shows what it reads, what it can send, and its privacy note.

| | App | Helper (exact version) |
|---|---|---|
| AP1 | Excel and files on OneDrive | `ms-365-mcp-server` 0.202.0 (Softeria, MIT, Node) |
| AP2 | Gmail | `workspace-mcp` 2.10.0 (taylorwilsdon/google_workspace_mcp, MIT, Python) |
| AP3 | Outlook mail | `ms-365-mcp-server` 0.202.0 |
| AP4 | Google Drive | `workspace-mcp` 2.10.0, `drive.file` only for uploads |
| AP5 | WhatsApp Business | Meta's official Cloud API through a **small connector of our own** |

Suggested order: files first (AP1), then the mail Ali really uses (AP2 or AP3).

**CN · Connections screen:**
- CN1 app cards;
- CN2 permission table;
- CN3 connect from the chat when needed;
- **CN4 — Recommended: "Read first, sending later"**: every app starts read-only, sending is a separate step per app, and each send still shows the card;
- CN5 activity list first.

**AF · Ask-before-send card:**
- **AF1 — Recommended:** the full email (from, to, subject, text, attachment) with Send / Edit / Don't send.
- AF2: one line, press to open the full email.

The sample is the quote Q-2026-0147 for Delta Steel Co.: total 313,745.10 EGP, deposit 94,123.53. These are the same numbers as the quotes page, checked.

**Privacy table (per connection):**
- the sign-in permissions asked (e.g. `gmail.readonly`, plus `gmail.send` only when sending is allowed; `Files.Read`; `drive.file`);
- where the data goes: read on the PC by the AI on the PC, never copied to another server;
- the sign-in key is kept in Windows Credential Manager;
- what Disconnect removes.

**✓ checks: 5/5 green.**
- licences allowed; exact versions; every app lists reads, sends, permissions and privacy;
- **every "Send" button on the page is inside an ask-before-send card;**
- the card's total = subtotal − discount + VAT, deposit = 30 %.
- Mutation: a Send button outside a card → ✗ (caught).
- Playwright: 0 errors, no overflow, 0 clipped, light/dark × 1280/390.

**Fixed openly:**
- The checker caught **my own sample mistake**: the card's amounts were in tenths of a pound, not piasters (it showed 31,374.51 instead of 313,745.10). Fixed in the data; the check was not changed.
- Two display bugs: the "asks first" tag took the card's style (a class-name clash), and the gold/plain buttons were swapped (Send must be the gold one).

**Research (licences from npm / PyPI, 8 Dec 2026):**
- Not picked:
  - `@modelcontextprotocol/server-gdrive` (archived);
  - `@gongrzhe/server-gmail-autoauth-mcp` 1.1.11 (ISC, no update since Aug 2025);
  - npm WhatsApp helpers (`whatsapp-business-mcp-server` 1.1.0 MIT, `whatsapp-mcp-server` 1.0.0 MIT: single-maintainer projects, used only as ideas);
  - anything for personal WhatsApp (against WhatsApp's terms).
- WhatsApp Business: *reading* needs a webhook (a public HTTPS address), so for now it is **send only**, with Meta's approved templates.

**Open points for the main session / Ali:**
1. The Microsoft helper is Node: ship Node (~30 MB) or write the few Graph calls ourselves (Rust/Python). Decide when building.
2. Our own Google/Microsoft app registrations are needed (sign-in screens show "Super App"). Google's review is needed for `gmail.readonly` if more than 100 users ever use it.
3. Publish, log in MOCKUPS.md, and wait for Ali's AP/CN/AF picks.

## Task 20 — CRM options page (`helper/crm-options`, 2026-12-08)

**Status:** built and checked; **not published** (the main session publishes). File: `mockups/crm_options.html` (English only, light + dark, desktop 1280 + phone 390).

**Options (each with checkbox + note box; sticky "Copy my picks" bar with select-text fallback; picks in localStorage inside try/catch):**
- **CR1** Board by stage (Enquiry → Quoted → Booked → On site → Invoiced → Paid).
- **CR2** Customer list + one customer page (jobs, quotes, money owed, notes).
- **CR3** Bookings calendar (which crane is with which customer, which days).
- **CR4 — Recommended:** "Today" first: who to call today, cranes moving in the next 4 days, money owed; the board and list are one tap away.
- **CR5** Customer cards (big cards, best on the phone).

**Sample (marked "sample", same world as the fleet + quote pages, today Tue 8 Dec 2026):** 15 customers K01–K15, 25 jobs J-101…J-136. Stages: enquiry 5, quoted 5, booked 4, on site 5, invoiced 3, paid 3 (= 25). 12 people to call today; money owed 1,606,260 EGP.

**✓ checks on the page (code, not the model): 7/7 green.** Stage counts add up to 25; owed = the sum of invoiced-unpaid jobs; the call list matches the rules; cranes on site = the fleet page's working cranes (C01, C02, C07, C05, C09, C06, C11); **no crane double-booked**; every job points to a real customer; the moving-soon list = bookings starting/ending today…+4 days.
- Mutation test: booking C05 twice (J-119/J-123 with J-124) → the checker shows "✗ double-booked: C05 J-119/J-124, C05 J-123/J-124". It catches it.
- Playwright: 0 errors, no overflow, 0 clipped, in light/dark × 1280/390.

**Bugs found and fixed openly (in the page, not by loosening a check):**
- The checker compared the on-site crane list in a different order from the fleet list → a false ✗. Made it compare as sets (order doesn't matter).
- "Cranes moving soon" showed only one crane: the filter missed cranes *coming back* within 4 days. Now it is today…+4 days for both start and end, sorted by date (C11 back 11 Dec, C01 back 12 Dec, C08 goes 12 Dec).

**Ideas from GitHub (licence-safe):** Krayin CRM (MIT, ~24k★): pipeline board + lead page; trycompai/crm (MIT): the "today" list idea. **Not used (AGPL/GPL):** Frappe CRM, SuiteCRM, EspoCRM, IDURAR.

**For the main session:** publish the page, add the link to MOCKUPS.md, and wait for Ali's picks before building anything.

## Task 21 — Morning dashboard options page (`helper/dashboard-options`, 2026-12-08)

**Status:** built and checked; **not published** (the main session publishes). File: `mockups/dashboard_options.html` (English only, light + dark, desktop 1280 + phone 390).

**Options:**
- **DB1** Four boxes (classic): money tiles + cranes / papers / jobs today / calls.
- **DB2 — Recommended:** "Needs you first": the urgent list (C04 licence blocks J-124, C10 inspection blocks quote J-131, 436,560 EGP 9 days late, 12 calls, 2 papers soon), then the crane bar, today's jobs and the money. It matches FL3 (fleet) and CR4 (customers), so the app feels like one thing.
- **DB3** The yard: 12 crane squares (colour + word + icon; red ring = expired papers).
- **DB4** Money first: a big "owed" number + quoted → invoiced → paid bars on one scale.
- **DB5** A morning note in words: the AI writes it, code checks every number, and each number opens its rows (Ali's AI1 rule).

**One sample table (marked "sample"):** 12 cranes (same as the fleet page) + 15 money papers (6 quotes, 6 invoices, 3 payments; same jobs as the customers page).
- Cranes: 7 working + 3 idle + 2 in service = 12.
- December 1–8: quoted 2,713,445 · invoiced 210,900 · paid 684,000 EGP.
- Owed 1,606,260 EGP (3 invoices; 436,560 late), the same as the customers page.
- Papers: 2 expired (C10 inspection, C04 road licence) + 3 within 30 days (C02 inspection 15 Dec, C07 insurance 18 Dec, C06 inspection 20 Dec) = 5.
- Jobs today: 5 jobs using exactly the 7 working cranes.

**✓ checks (code, recounted a second, separate way, compared with what is *shown*): 6/6 green.**
- **Mutation 1:** the "paid" box shows +1,000 → ✗ money check.
- **Mutation 2:** C08 marked working with no job → ✗ "6 jobs use exactly the 8 working cranes".
- Playwright: 0 errors, no overflow, 0 clipped, light/dark × 1280/390. The hover tooltip on the bars works ("2 in service: C03, C12").

**Charts guidance followed (dataviz skill):**
- Crane split = one segmented bar (3 parts) with a legend; money = stat tiles, not charts; DB4 = one axis only.
- Colours validated with the palette checker: light and dark both pass the colour-blind checks (worst ΔE 12.6 / 12.8). Light mode has a contrast warning, so the numbers are always written as text and there is a table view.
- **Fixed openly:** the "2 in service" segment label was cut off (the overflow check missed it because the text was clipped inside the segment); the segments now show numbers only, and the legend names them.

**Ideas:** Tremor (Apache-2.0): KPI cards with a sub-note; Apache Superset (Apache-2.0): one filter row above everything (later). Metabase is AGPL, so only the general idea of a written summary is used, no code.

**For the main session:** publish, log in MOCKUPS.md, and wait for Ali's pick.

## Task 17 — Options page: crane fleet manager — ✅ page made (Ali decides)
- **Status:** ✅ 2026-12-08, branch `helper/fleet-options`. **Not published** (the main session publishes it in Ali's
  account). File: `mockups/fleet_options.html`.
- **Page:** one group "FL · How the fleet is shown", 5 options, each with the same 12 sample cranes, a list and one crane's page, desktop + phone
  (390 px, two phone screens: list and crane page), light/dark, checkbox + note each, sticky "Copy my picks"
  (select-text fallback), picks in localStorage (try/catch), English only.
  - FL1 table + crane page beside it · FL2 cards · **FL3 "Needs you today" first, then the list (Recommended)** ·
    FL4 grouped by site · FL5 this month on a calendar (S service / I inspection / P papers).
- **Sample (marked "sample"):** 12 cranes from all 8 makes (XCMG, Sany, Hitachi, Liebherr, Demag, Terex, Zoomlion,
  Grove), 20–500 t, built 1987–2008, 7 sites. Today = 8 Dec 2026. Status: 7 working + 3 idle + 2 in service = 12.
  "Needs you" (expired, ≤ 14 days, or a working crane ≤ 25 h from service): **7 things on 7 cranes**. They are C04's road
  licence (expired 7 days ago), C10's inspection (expired 10 days ago), C11's and C01's service (10 h and 20 h),
  C02's inspection (7 days), C07's insurance (10 days) and C06's inspection (12 days).
- **Numbers checked by the page itself** (6 ✓ lines at the top, computed from the one table at the bottom):
  - the status counts add up to 12;
  - hours to service = next service − hours;
  - every crane is within one 250 h service step;
  - the "needs you" count matches;
  - all cranes are 20–500 t and built 1987–2008;
  - working cranes have a job and an operator, the others have none.
- **Checked:** Playwright at 1280 and 390, light and dark. 0 script errors, no sideways scroll, nothing clipped,
  5 options, 6/6 checks ✓, ticking + a note fill the bar ("FL1: test note").
- **GitHub search first** (`gh api search/repositories`): LubeLogger (`hargata/lubelog`, MIT, 3.0k ★) reminders
  due by date **or** by distance/hours, whichever comes first, with urgency levels. That idea is used for service by
  hours and papers by date. OdoDash (MIT) and mashina (MIT) supplied the idea of one vehicle's page with its papers and
  history. Not usable: Snipe-IT, Fleetbase (AGPL). No code copied; ideas only.
- **Why FL3:** Ali's ask is "what needs Ali today". FL3 puts the 7 items first (expired first) and keeps the
  full list one scroll below. FL5's calendar is good for planning but doesn't fit a phone.
- **Open points for the build (after Ali picks):** where the real data comes from (Ali's Excel sheets → an import,
  or typed in the app), the service interval per crane (250 h is a sample), the hours per day used for FL5
  (10 h sample), and the papers each crane has (road licence, insurance, lifting inspection, operator licence?).

## Task 18 — Options page: quotes and invoices for crane hire — ✅ page made (Ali decides)
- **Status:** ✅ 2026-12-08, branch `helper/quote-options`, file `mockups/quote_options.html`. **Not published.**
- **Page:** group "QT · The quote screen and its PDF", 5 options, each with the quote screen, the printed PDF (or invoice) and a
  phone view. Light/dark, checkbox + note, sticky "Copy my picks" (select-text fallback), localStorage in try/catch,
  English only.
  - QT1 classic form + classic PDF · QT2 step by step · **QT3 "Say it, the app fills it, code checks it"
    (Recommended: Ali's rule AI1)** · QT4 quote → invoice on one line (deposit taken off) · QT5 minimal PDF.
- **Sample job (marked "sample"):** Delta Steel Co., crane C05 Terex AC 100 (the same crane as Task 17's fleet).
  - Lines: crane hire 6 days × 38,000 = 228,000.00; mobilisation + return 18,500.00; operator + rigger
    6 × 2,400 = 14,400.00; overtime 9 h × 3,200 = 28,800.00. Subtotal 289,700.00.
  - Discount 5 % −14,485.00 → 275,215.00; VAT 14 % 38,530.10; **total 313,745.10 EGP**.
  - Deposit 30 % 94,123.53 + balance 219,621.57; USD line $6,357.55 at a sample 49.35.
- **Money checked by code in the page:** amounts are kept in piasters (whole numbers), rounded half up once per
  step. A second, separate calculation (decimals, line by line) must agree to the piaster. 7 ✓ lines: every line
  = qty × rate, subtotal, discount, VAT, total, deposit + balance = total, USD. A ✗ would show in coral.
  Hand check: 313,745.10 × 0.30 = 94,123.53; 313,745.10 ÷ 49.35 = 6,357.549… → 6,357.55.
- **Checked:** Playwright 1280/390, light/dark: 0 errors, no sideways scroll, nothing clipped (the item tables
  were 10 px too wide at first and now scroll inside their box), 5 options, 7/7 ✓, picks bar works.
- **GitHub search first:**
  - Invoify (`al1abb/invoify`, MIT, 6.4k ★): live totals beside the form, PDF preview.
  - invoice-builder (`piratuks/invoice-builder`, MIT): offline-first quotes → invoices (QT4).
  - SolidInvoice (MIT): status line.
  - Not usable: Invoice Ninja (source-available, not MIT), easy-invoice-pdf and Invoicerr (AGPL).
  - Ideas only, no code.
- **Open points for the build:**
  - **Egypt's e-invoice (ETA) system:** registered companies must issue tax invoices through it. The app's PDF can be
    the quote and a copy, but the official tax invoice may have to go through ETA. Ask Ali / his accountant before
    building invoices.
  - Whether VAT applies to mobilisation (assumed yes), the price list (where the day rates come from), the
    overtime rule (per started hour after 10 h, sample), the USD rate source (typed by Ali, or fetched only when he
    allows the internet), and Arabic on the printed PDF (the interface stays English-first; the customer's PDF
    may need Arabic).

## Task 16 — Jais-ASR measured against today's speech model — ✅ measured 2026-12-09 (main sessions)
- **Result (same clips, order and `asr_eval` scoring as Qwen3-ASR; Q8_0 + mmproj F16, fork 35999d10 + patch):**
  | FLEURS ar_eg | Jais-ASR words / letters wrong | Qwen3-ASR words wrong | Jais bad clips (≥ 30 % words wrong) | Jais s/clip (cloud CPU, 4 threads) |
  |---|---|---|---|---|
  | test 428 | **7.29 % / 4.19 %** (two separate runs agree) | 9.35 % | 18 | 8.1 |
  | train 300 | **9.42 % / 5.64 %** | 11.41 % | 23 | 7.4 |
  Memory: about 12–14 GB with one slot and `-c 4096` (this box's limit stopped it a few times; the run resumes clip
  by clip). Per-clip files: `docs/measures/jais_asr_fleurs_ar_eg_test428.jsonl`, `…_train300.jsonl`.
  Per-word "how sure" scores: they exist in the same shape (HANDOFF 47). Ali picked JS3 (Jais for Arabic, Qwen for
  English); the engine is in the Windows build (HANDOFF 48/50). Still open: speed and memory on the PX13.
- **History:** 2026-12-08, branch `helper/jais-asr`: licence step done, the measuring was blocked then (below).
- **Licences (all OK for commercial use):**
  | Part | Where (exact version) | Licence |
  |---|---|---|
  | Jais-ASR weights (GGUF) | `IFM/Jais-ASR-GGUF` rev `3e7418cf479a454782a95b03db32c41f3002a0e2` | Apache-2.0 (model card `license: apache-2.0`) |
  | Original weights | `IFM/Jais-ASR` rev `1323995fa189c479369a3929be0e95039eba5cba` | Apache-2.0 |
  | Engine patch `llama.cpp-jais-asr.patch` (53,904 bytes, sha256 `e195f6b4…419ec`) | same GGUF repo | Apache-2.0 (the repo's licence) |
  | Engine fork | `github.com/MBZUAI-IFM/llama.cpp`, branch `model/K2Horizon`, commit `35999d101cf2233fc54f09c3c8d599da7303ce02` | MIT (its LICENSE: "The ggml authors") |
  One third-party listing mentions CC-BY-NC-4.0, but it refers to another repository; both IFM repos say Apache-2.0.
- **What the patch touches** (read before building): `common/` (arg parsing `--language`, chat, sampling,
  `jais-language.h`), `tools/mtmd/` (audio encoder, `qwen3a.cpp`), `tools/server/` (the `/v1/audio/transcriptions`
  path), conversion scripts and two tests. Source only; no downloads at run time.
- **Blocked:** applying the patch and building the engine in this cloud box was refused by the session's automatic
  permission check (twice), so no numbers yet. Nothing was run around it. The weights are downloaded here
  (`/opt/work/jais/`, Q8_0 5.39 GB + audio part F16 1.33 GB, the 8-bit pair the makers say matches full accuracy).
  Nothing went to Ali's devices.
- **Ready to run once allowed** (same clips and scoring as Qwen3-ASR's 9.35 % / 11.41 %):
  ```
  cd /opt/work/jais/llama.cpp && git apply ../llama.cpp-jais-asr.patch
  cmake -B build -DCMAKE_BUILD_TYPE=Release -DLLAMA_CURL=OFF && cmake --build build -j3 --target llama-server
  build/bin/llama-server -m ../Jais-ASR-Q8_0.gguf --mmproj ../mmproj-Jais-ASR-F16.gguf --port 8091
  python3 -I app/sidecar/transcribe/asr_eval.py http://127.0.0.1:8091 /opt/work/fleurs/ar_eg/test.tsv /opt/work/fleurs/ar_eg/test 428
  ```
  Train 300 needs the FLEURS ar_eg train set; this box has only dev 295 + test 428, so it must be downloaded.
- **What the makers report** (not our measure): 22.83 % WER at Q8_0 vs 22.85 % full size, averaged over the six
  sets of the Open Universal Arabic ASR leaderboard, where they also list Qwen3-ASR-1.7B as behind. Ours must be
  measured on the same FLEURS ar_eg clips before any decision.
- **"Not sure" scores:** the patched server keeps llama.cpp's sampling, so per-token chances (`n_probs` /
  `logprobs` on `/v1/chat/completions`) should exist in the same shape as with Qwen3-ASR; **not checked yet**
  (needs the built engine). The output also carries a language/dialect label and `[IFM-NoTranscript]` for no speech.
- **Expected cost on the PX13** (from the sizes, not measured): 6.7 GB on disk vs Qwen's ~2.5 GB, and a 4B
  decoder vs 1.7B, so roughly 2× slower per clip unless the GPU carries it.
- **Waiting on Ali:** allow the build step (the permission check), then this task finishes in this box.

## Task 19 — Phone offline search: speed and correctness on a big library — ✅ measured (offline.rs unchanged)
- **Status:** ✅ 2026-12-08, branch `helper/phone-search`. One new file: `app/phonelink/tests/offline_search_big.rs`.
  `offline.rs` is **not** changed; the proposed change is below for the main session.
- **What it does:**
  - Builds libraries of 1,000 / 20,000 / 50,000 passages in 3 saved libraries ("Manuals", "Site reports",
    "تقارير") and many books. Each passage has 30–70 crane words (40 Arabic + 40 English + 12 filler) plus 2 rare
    words of its own (a made-up Arabic word, an English code or a number like 31,245.67).
  - Each query takes 1–2 of a passage's rare words and up to 3 more of its words, typed in many ways: ة→ه,
    ا→أ/إ/آ, ي→ى, tashkeel/tatweel, hidden direction marks, و/ب/ف/ك before ال, Eastern and Persian digits,
    CAPITALS, plurals, extra spaces / new lines / tabs / Arabic comma, padding. It may add words no library has
    ("where", "صفحة") or a cut-off half word.
  - A query may also be limited to its own library (must be found) or to another library (must not be found).
- **Checks per query:**
  - the passage is **first**, scores 100 when it holds every word asked, and there is no tie at the top;
  - scores are 1–100 and best first;
  - no hit comes from another library when one is chosen.
- **Results:**
  | Run | Queries | Wrong | Different shapes |
  |---|---|---|---|
  | release, 1k + 20k + 50k, seed 1919 | 10,000 | **0** | 7,133 (71 %) |
  | release, held-out seed 808080 | 10,000 | **0** | 7,244 (72 %) |
  | default unit run (debug: 1k + 20k), seed 1919 | 2,500 | **0** | 2,095 (83 %) |
- **Generator bug found and fixed (said openly):** the first "rare" words had only 16³ = 4,096 forms, so at 20,000
  passages two passages shared a "rare" word. 159 of 2,000 were reported wrong, but they were unrealistic cases, not
  a search bug. Now 5 syllables (about a million per kind), and a new test `rare_words_are_really_rare` checks
  100,000 of each stay unique after cleaning.
- **Speed and memory** (`cargo test --release --test offline_search_big speed -- --ignored --nocapture`, 200 queries
  per size, **this cloud box's x86 CPU, not a phone**: a mid-range Android phone is likely 2–4× slower):
  | Passages | Saved copy (JSON) | Memory (RSS growth) | p50 | p95 | max |
  |---|---|---|---|---|---|
  | 1,000 | 1.1 MB | 4.5 MB | 0.4 ms | 1.4 ms | 1.9 ms |
  | 20,000 | 21.6 MB | 79.6 MB | 14.3 ms | 53.0 ms | 67.0 ms |
  | 50,000 | 54.0 MB | 111.8 MB | 52.3 ms | **176.1 ms** | 218.1 ms |
  At 50,000 the slow queries pass 150 ms here, so on a phone 20,000 will likely pass it too.
- **Where the time goes:** `search` reads every word of every passage **twice per query word**: once to count
  how many passages hold it (the weight), once to score. One query word = one full pass = 15.1 ms at 50,000
  (5.7 ms at 20,000). A query with 4–5 words makes 8–10 passes. Memory: every passage keeps its text **and** its
  words as separate strings (about 52 words each).
- **Proposal for the main session (not built here):** build a word index once when the saved copy is loaded
  (word → list of passage numbers), and keep it beside `Saved`.
  - Measured: built in 4 / 113 / 311 ms for 1k / 20k / 50k (100,092 words at 50k). One lookup takes 0.9 µs.
  - Weight = the length of the word's list. Score = add the weight to each passage in the list. The work is then
    the size of the lists for the words asked, not the whole library, so it should drop to about 1 ms.
  - Results stay the same, so keep this test as the check: same hits, same order, before and after.
  - Optional: store words as numbers (u32 ids) to cut memory roughly in half at 50k.
- **Open:** run the speed test on the real phone once the first APK exists.

## Task 22 — The engine as a quiet Windows service (`helper/engine-service`, 2026-12-08)

**Status:** code + tests done; **nothing run on Ali's PC**, no workflow changes. Files:
- `app/engine/src/service.rs` (new) and `app/engine/tests/service.rs` (new).
- Also, as needed and said openly: `pub mod service;` in `app/engine/src/lib.rs`, and a **test-only** dev-dependency `quick-xml = "=0.42.0"` (MIT) in `app/engine/Cargo.toml` + Cargo.lock. It is not in the app; it is used as an independent XML reader for the checks.

**Which way (Microsoft docs, read 2026-12-08):**
- **Per-user Scheduled Task: chosen.**
  - Logon trigger for your own user, `LogonType=InteractiveToken`, `RunLevel=LeastPrivilege`.
  - No admin needed: the RegisterTask docs limit only *boot* triggers to Administrators. "Access is denied" comes from asking for highest rights (`/RL HIGHEST`), which we never do.
  - It has a restart rule built in: `RestartOnFailure`, Count ≥ 1, Interval 1 min … 31 days.
  - It runs on battery, `IgnoreNew` blocks a second copy, it is `Hidden`, and it has no time limit (`PT0S`).
  - Sources: learn.microsoft.com Task Scheduler schema pages (RestartOnFailure, Count, Interval, LogonTrigger), "Logon Trigger Example (XML)", "Security Contexts for Tasks", TaskFolder.RegisterTask, schtasks /create.
- **Run key (`HKCU\…\CurrentVersion\Run`): fallback only.**
  - No admin either, but the command line may be **at most 260 characters** ("Run and RunOnce Registry Keys" docs). Long OneDrive or Arabic folders can pass that.
  - It has no restart rule.
  - Used only if a company policy refuses the task. If the line doesn't fit, the app says so plainly.

**What the code does (it writes; the app runs, after asking Ali):**
- `choose(setup, task_allowed)` → Task / RunKey / a plain-words refusal. Refusals: not a full path, a forbidden character, path longer than 259, bad user, control character in an argument, too long for the Run key.
- `task_xml` builds the exact XML; `task_xml_file` writes it as UTF-16 LE with BOM (the format Task Scheduler exports).
  - The task name is "Super App Engine", at the library root: no folder is left behind by undo.
  - Logon delay 15 s; restart 3 times, 1 min apart.
- `command_line` / `quote_arg` follow Windows' CommandLineToArgvW rules: the program path is always quoted, and backslashes are doubled before a quote.
- `install` → steps + a **receipt**. It doesn't use `/F`, so an existing task with our name is never overwritten silently. Steps are argument lists for `std::process::Command`, never a shell line.
- `undo(receipt)` removes exactly what was added: for the task, `/End` then `/Delete`; for the Run key, deletes the one value. A changed receipt file naming another task or Run value (e.g. Defender, OneDrive, HKLM) is refused.
- Health + restart reuse the existing rules:
  - Inside the service, `supervisor_config` uses the same settings as today (check every 2 s, 3 misses, `RestartPolicy::default`).
  - Outside, `Watch` uses the same "3 misses in a row" + `CrashGuard`: restart after 1, 2, 4, 8, 16 s, then **tell Ali**, and stay quiet until "Try again".

**Tests (`cargo test --test service`): 5/5 green.** The generator mixes:
- users: Arabic, spaces, `&`, `'`, UPN, SID, domains, and bad names;
- paths: Program Files, AppData\Programs, OneDrive with Arabic company names, UNC, `&`/`'`;
- HARD bits: RLM/LRM marks, Eastern digits, emoji, double spaces, long paths around 259/260, trailing dot, forbidden characters, relative paths, `/`;
- arguments: quotes, trailing backslashes, empty, Arabic, control characters.

Each case is checked by **independent** code: quick-xml must parse it, Command/UserId/WorkingDirectory/settings must read back exactly, and the Arguments + Run key line are split back by a separate CommandLineToArgvW copy. The UTF-16 file decodes back to the same XML, install/undo touch only our names, and a refusal must match a separately written rule.

| run | right | shapes |
|---|---|---|
| default 2,500 (seed 2212) | 2,500/2,500 | 98.2 % |
| 10,000 (seed 2212) | 10,000/10,000 | 94.8 % |
| held-out 10,000 (seed 606060) | 10,000/10,000 | 94.4 % |

- All 8 outcomes are reached (5,377 task · 2,239 Run key · 835 not full · 615 too long · 325 bad user · 324 bad arg · 259 bad char · 26 too long for the Run key).
- **Mutations:** without `&` escaping, the XML no longer parses (caught); without backslash doubling, 679/2,500 wrong.
- **Fixed openly (generator, not the check):** the "every outcome reached" assert found the generator never made a bad user name and made too many control-character arguments (612). It now adds bad users (4 %) and control-character arguments (4 %).
- The whole engine suite is green; clippy is clean for the new files.
- The Windows-target check of the engine can't run in this container (a dependency's build needs MSVC `lib.exe`). `service.rs` has no Windows-only code, so the Linux build compiles all of it.

**Still open (main session / Ali):**
1. The app's program needs a `--engine-service` start that runs `Supervisor` with no window (`windows_subsystem = "windows"`).
2. A Settings switch "Start the engine with Windows" that shows what will be added and asks first; saves the receipt; "Remove" runs `undo`.
3. A first real test on a Windows CI runner (`schtasks /Create` as a standard user, `/Query`, `/Delete`). Not added here: no workflow changes allowed.

## Licences screen (A1 + A3) and older-copies line (F1) — ✅ built (Ali OK U1–U9 + OK, 2026-12-08)
- **Status:** ✅ built on `ccr-f1e0b890-sxka2i`, except **U5 (phone)**: see "Not done". Written here because
  Ali asked this session not to edit HANDOFF / MOCKUPS / LESSONS; the main session copies these in.
- **Pages:** options https://claude.ai/artifact/Tr3reGLRxC9Hsggar9DN2q (Ali: A1, A3, F1); combined
  https://claude.ai/artifact/Fo5jaSuiUCNfdbyd5xwXWH (`mockups/licences_space_combined.html`; Ali ticked
  U1–U9 + OK). **For MOCKUPS.md:** both rows, picks "A1 + A3 + F1", then "OK U1–U9 → built 2026-12-08".
- **Built:**
  - U1–U4: Settings → About (version + "Open-source licences (444)") → `LicencesView.tsx`. Groups AI engine 1 ·
    Screens 6 · Python helpers 15 · App (Rust) 422, folded until pressed. The search opens only groups with a
    match ("1 of 422"), highlights the word and ignores CAPITALS, extra spaces and invisible marks. A part shows its full
    licence texts. The list is read from `public/licences.json` inside the app (no internet). Logic in `licences.ts`.
  - U6–U9: `OldCopiesLine.tsx` on the Models screen: "Older copies kept aside: 66.4 GB (1 model) · Free this
    space…". It asks first, then "Move to Recycle Bin". If Windows refuses (too big for the bin), nothing is deleted,
    a second coral card offers "Keep it" (the main button) or "Delete 66.4 GB for good". There is no line when nothing is kept.
  - Rust `src-tauri/src/old_copies.rs` (`OldCopies`, commands `old_copies_view`, `old_copies_free`). Only a folder
    directly inside `old_models` (no `..`, no slashes, no links) can be touched, so the model in use never is.
    "For good" works only for a folder Windows refused in this run. The bin is the `trash` crate **=5.4.0 (MIT)**:
    its Windows call uses "no UI + allow undo + warn before destroying", so a too-big item is skipped and reported,
    never destroyed silently.
- **Changed from the combined page (said openly):** the page's "Windows keeps at most 47.6 GB" sample number is
  not shown. Reading the bin's real limit needs the volume's registry key; instead the app **tries** the bin and
  shows the second ask when Windows says no. Same safety, no guessed number.
- **Found and fixed on the way:** typenum's `LICENSE` file is only "MIT OR Apache-2.0" (17 letters), and the
  screen would have shown that as a licence text. `scripts/licences.py` `only_names` now drops such files when the part
  has real texts. New rule in the test: every part has a text ≥ 300 letters, and every text is ≥ 100.
  List regenerated: **444 parts** (rust 422 with `trash`), 318 texts, 0 not safe.
- **Tests:**
  - `tests/licences.test.ts` runs on the real list: 2,500 searches, 0 wrong, 83 % shapes. At 10,000: seed 4343
    0 wrong / 73 %; held-out seed 777001 0 wrong / 72 %. It has its own independent answer, not taken from
    `licences.ts`.
    - Mutations caught: no invisible-mark cleaning → 898 wrong; "any word" instead of "every word" → 1,406 wrong.
    - The first version checked with the same function it tested, so the "any word" break was caught only by an
      example. Fixed, stated openly.
    - Shapes were 51 % at 10k, so the generator was widened (up to 3 words, word position); the bar was not lowered.
  - `tests/old_copies.rs` has examples and a link test. Generator: 2,500 cases 0 wrong (90 % shapes); 10,000 seed
    5150 0 wrong (79 %); held-out 919191 0 wrong (80 %).
    - Each case has random folders (Arabic, spaces, `-k` names, sub-folders, stray files), a random bin room, a late
      error, and evil names (`..`, `../models/brain`, `/etc`, `C:\Windows`…). It checks sizes add up, and that the
      model in use and Ali's files are untouched.
    - Mutation "for good without a refusal" → 917 wrong.
    - A second mutation (dropping the name check) was **not run**: the permission check stopped it, rightly,
      because with the guard removed an evil name like `/etc` could reach a real folder.
  - `scripts/shot_licences.cjs`: all pass (light/dark × 1280/390): groups, search, part text, line → ask →
    moved, too big → Keep it. Images `docs/img/about_*`, `licences_*`, `oldcopy_*`.
  - Totals: vitest 42 files 355 passed / 1 skipped; desktop `cargo test` 278 passed / 0 failed; clippy 7 → 6.
- **Windows build (run 48173160537):** engine and most app tests passed on Windows for the first time. It stopped at
  `code_chat` ("refused:nobox": the locked code box didn't start on the Windows runner). The reason wasn't in
  the log, so `tests/code_chat.rs` got `the_box_starts_here`, which prints Windows' own error. The next run shows why.
- **Not done:** U5 (phone). The phone app has no Settings screen yet (tabs: home, chats, voice, libraries), and the
  phone screens belong to the main session. `LicencesView` works at 390 px, so adding it is one entry in
  `MobileApp.tsx` once a phone Settings/About place exists.
- **PX13 check:** a real 66.4 GB folder into the Recycle Bin (fits or refused) on Ali's drive.

### Lesson (for LESSONS.md): Throw away safely — the Recycle Bin first, and only the folder you mean
1. **Analogy:** clearing a storeroom. You only touch the boxes on the "old" shelf, never the shop. Everything goes
   to the skip outside first, where you can still pull it back. If the skip is too small, you don't burn the box
   quietly: you come back and ask "it doesn't fit; throw it away for good?". **Real:** older model copies sit in
   `old_models`. The app frees one only when Ali asks. It tries the Recycle Bin first, and only if Windows refuses
   does a second question offer "Delete for good".
2. **Key code** (`app/desktop/src-tauri/src/old_copies.rs`):
   ```rust
   let p = inside(&self.old, name)?;          // one plain folder name inside old_models, not a link: nothing else
   if for_good {
       if !refused.contains(name) { return Err("first move it to the Recycle Bin".into()); }
       std::fs::remove_dir_all(&p)?;          // only after Windows said no to the bin, and Ali said yes again
   }
   let r = self.bin.recycle(&p);              // Windows' own Recycle Bin (trash crate, MIT)
   if gone(&p) { return Ok(Freed::Recycled { bytes }) }      // he can get it back
   refused.insert(name.to_string());          // still there: Windows refused
   Ok(Freed::TooBig { bytes, why })           // the screen asks the second question
   ```
3. **Safety:** data is the risk. Three guards: (1) only a folder **directly inside** `old_models`, so the model
   in use and Ali's files can't be reached, whatever name is sent; (2) the Recycle Bin first; (3) "for good" only
   after Windows refused that same folder. The generator tries 10,000 random cases with evil names and checks
   every byte outside `old_models` stays.
4. **How it looks:** `docs/img/oldcopy_ask_light_1280.png`, `oldcopy_toobig_light_390.png`,
   `licences_search_dark_1280.png`.
   ```
   📦 66.4 GB kept aside ─► "Move to Recycle Bin?" ─► Recycle Bin ✓ (restore later)
                                                └─► too big ─► "Keep it" (main) / "Delete for good"
   ```
5. **Practice task:** in `tests/old_copies.rs`, add a case where the folder name is `brain-1796644800/../..` and
   check `free` refuses it. Run `cargo test --test old_copies`.
6. **Terms:** Recycle Bin / سلة المحذوفات · delete for good / مسح نهائي · path / مسار الملف · guard / حارس (شرط
   بيمنع الغلط) · open-source licence / رخصة الكود المفتوح · search highlight / تلوين الكلمة اللي بتدوّر عليها

## Task 14 — Options page: "Not sure" marks (A / B / W, + E = W + B) — Ali decides
- **Status:** ✅ page made + W measured 2026-12-08, in this cloud box (not the PX13). On the session branch
  `ccr-f1e0b890-sxka2i` (Ali asked for Tasks 13–15 there), not `helper/notsure-options`; said openly.
  **Not published** (the main session publishes it in Ali's account).
- **Page:** `mockups/notsure_options.html` — one group "N · How not sure is shown", 4 options (N-A, N-B, N-W, N-E),
  each the **same** Transcriber screen (Hany's Egyptian Arabic voice note about a crane lift at Ahmadi, 8 lines:
  12.5 + 0.9 + 0.6 = 14 t, 14 / 17.5 = 80 %, sums made by code on the page), desktop + phone, light + dark,
  checkbox + note per option, sticky "Copy my picks" bar (select-text fallback), picks in localStorage (try/catch),
  measured numbers above each mock-up. **Recommended: N-E.** Checked with Playwright at 1280 and 390, light and dark:
  4 options, no sideways scroll, no script errors, ticking + a note fill the bar ("N-W: test note").
- **Files added besides the page (said openly):** `app/sidecar/transcribe/sure_words.py` (measure only, like
  `sure_pick.py`) + `test_sure_words.py`. `transcribe.py` not changed.
- **How W was measured:** the saved runs of earlier tasks were not in the repo, so new runs were made with every token's
  score kept (`app/engine/tests/speech_memory_run.py`, the same engine and router as Task 15): Arabic FLEURS ar_eg
  **dev 295** + English en_us test i<150 = **tune** (picks the word cut-off); Arabic **test 300** (Task 15's "after"
  run, seed 7) + English i≥150 = **held-out** (checked once). 0 errors. A word = its tokens; its score = its least
  sure token; coloured when the chance < cut-off. A coloured word is "really wrong" when the alignment with the correct
  text (asr_eval `clean`, the same as every WER) says it was changed or added. Picked on tune by the same rule as
  Tasks 1/9 (most wrong lines marked, ≤ 10 % good lines marked): **chance < 0.42**.
  `python3 -I sure_words.py --tune ar_dev.jsonl en_tune.jsonl --held ar_test.jsonl en_held.jsonl`
- **Results, held-out Arabic (300 clips: 19 wrong lines = WER ≥ 30 %, 138 good = WER ≤ 5 %):**
  | Option | Good lines with a mark | Wrong lines with a mark | Good English lines with a mark |
  |---|---|---|---|
  | A · one rule (today) | 20/138 = **14.5 %** (≈ 1 in 7) | 19/19 = **100 %** | 3/99 = 3.0 % |
  | B · Arabic its own (−0.07 / 0.04) | 7/138 = **5.1 %** | 18/19 = 94.7 % | 3.0 % |
  | W · words < 0.42 | 9/138 = 6.5 % | 15/19 = 78.9 % | 0/99 = 0 % |
  | **E · W + thin edge from B — Recommended** | 12/138 = 8.7 % | 18/19 = **94.7 %** | 3.0 % |
  W's words: 75 of 5,422 words coloured (1.4 %); **61/75 = 81 % really wrong**; but only 61/434 = 14 % of the wrong
  words get coloured (the model is often confidently wrong). Every good line W marks has exactly **one** coloured word.
  E's 12 good-line marks: 5 a single word, 3 a thin edge only, 4 both. The one wrong line B misses (WER 39 %) has no
  coloured word either, so E misses it too. Mid lines (5–30 % WER, 143): A marks 78, B 61, W 39.
- **Honest limits:** only 19 wrong Arabic lines → the "wrong lines" column is rough (±10 points). Task 9 measured B
  on other clips at 8.1 % / 84.6 %; this run gives 5.1 % / 94.7 %. English has 1 wrong line in 300, so its column
  only shows false alarms. **Words have no times:** Qwen3-ASR gives a time per line, so pressing a coloured word
  can only replay its line (the page says so).
- **Why E is recommended:** Ali's complaint is coral on good Arabic lines. E cuts it from 1 in 7 lines (full coral
  fill) to 1 in 11, and most of those are one small coloured word instead of a whole line, while marking as many
  wrong lines as B (18/19) and pointing at the word in 15 of them. If Ali wants the fewest marks: B. If he wants
  nothing missed: A.
- **If Ali picks E (for the main session):** `transcribe.py` keeps per-token scores per line (they are already read
  in `ask_chat`), adds `words: [{text, sure}]` with the 0.42 cut-off and B's Arabic line rule; the screen draws
  `.wd` words + a thin `border-inline-start` edge (no fill). Tests: `test_sure_words.py` style.
- **Tests:** `test_sure_words.py`: 10,000 generated transcripts with known changes (seed 14) **0 wrong**, held-out
  2,500 (seed 1414) **0 wrong**, 64 shapes (Arabic + English, Eastern digits, tashkeel, punctuation-only tokens,
  added / missing / changed words) + one token-to-word case. **Bug found by it and fixed before use:** on a tie
  the first alignment walk marked a right word wrong ("a b" heard as "b X"): **541 of 10,000** cases wrong with the
  old walk; now it prefers same word → added → missing → changed. `pytest app/sidecar/transcribe`: 14 passed, 1 skipped.

### Lesson (for LESSONS.md): Point at the word, not the whole line
1. **Analogy:** a teacher who circles one wrong word helps more than one who paints the whole sentence red, but a
   teacher who circles words still misses some mistakes, so she also puts a small tick in the margin when the
   whole sentence feels off. **Real:** the speech model scores every piece of every word. Instead of colouring a
   whole line when its average is low (A/B), we colour only the words it doubted (W), and keep a thin edge from
   the line rule (E) for wrong lines with no doubted word.
2. **Key code** (`app/sidecar/transcribe/sure_words.py`, shortened):
   ```python
   for tok, lp in toks[k + 1:]:                 # the tokens after <asr_text> (the words, not "language Arabic")
       if tok in END: continue                  # the end-of-answer token is not a word
       if not out or tok.startswith((" ", "Ġ")):
           out.append([tok, lp])                # a space starts a new word
       else:
           out[-1][0] += tok                    # the rest of the same word
           out[-1][1] = min(out[-1][1], lp)     # a word is as unsure as its least sure piece
   coloured = [w for w in words if w[1] < math.log(0.42)]   # under a 42 % chance → coral
   ```
3. **Safety:** colour never changes or hides a word; a missed mark only means one fewer hint, so we measured how
   often that happens (14 % of wrong words get coloured) instead of promising more. All runs were on 127.0.0.1;
   nothing was sent anywhere.
4. **How it looks:** `mockups/notsure_options.html` (N-E):
   ```
   ▶ 0:26  Hany  على نص قطر 18 متر الجدول بيقول [17] طن …     ← thin coral edge + the doubted word
   ▶ 0:34  Hany  هنفرد الرجول كلها [والبلاطات] تحت كل رجل
   ```
5. **Practice task:** run `sure_words.py` with the held-out files and read the "W at other chances" lines. At which
   chance does W start marking good lines? Why is nothing coloured below 20 %? (Hint: the model always picks its
   most likely piece.)
6. **Terms:** word-level confidence / ثقة الموديل في كل كلمة · alignment / مطابقة الكلمات بالترتيب ·
   false alarm / إنذار كدّاب · token / قطعة من الكلمة · held-out set / عينة مخبّية للاختبار

## Task 15 — Speech engine memory through the app's router (`cache-ram 0`)
- **Status:** ✅ measured 2026-12-08 in this cloud box (4 CPUs, CPU only, not the PX13). On the session branch
  `ccr-f1e0b890-sxka2i` (Ali asked for Tasks 13–15 there), not `helper/speech-memory`; said openly.
  Files: `app/engine/tests/speech_memory.rs` (new test), `app/engine/tests/speech_memory_run.py` (the run + compare
  script), this file. No app code changed.
- **It reaches the engine ✅:** the preset written by the real `superapp_engine::speech::router_preset()` (test
  `write_real_speech_preset`) holds `cache-ram = 0`; the router started with the app's exact arguments
  (`--models-dir … --models-max 0 --no-models-autoload --models-preset …`, as `host.rs`) and `POST /models/load`
  (as `router.rs`) starts the speech engine as
  `llama-server … --alias speech --ctx-size 4096 --cache-ram 0 --model …/speech/Qwen3-ASR-1.7B-Q8_0.gguf --mmproj …`
  (read from the engine process's own command line).
- **New test:** `speech_preset_holds_cache_ram_0` (exactly one `cache-ram = 0` and `ctx-size = 4096` inside
  `[speech]`, the two files by full path, values safe for llama.cpp's preset reader, and the Team P sections never
  carry a `[speech]`). Checked that it **fails** with `cache-ram` taken out of `speech.json` and passes with it back.
  `cargo test --test speech_memory`: 2 passed.
- **300 FLEURS ar_eg test clips through the router** (seed 7, the same clips as Task 1), llama.cpp b12966 built from
  source (commit `9a811bab…`), model files checked against `speech.json`'s SHA-256. Engine memory (RSS of the engine
  process the router started), MB:
  | clips | 0 | 25 | 50 | 75 | 100 | 125 | 150 | 175 | 200 | 225 | 250 | 275 | 300 |
  |---|---|---|---|---|---|---|---|---|---|---|---|---|---|
  | before (no key) | 4560 | 5284 | 5785 | 6316 | 6856 | 7363 | 7876 | 8453 | 8977 | 9463 | 10028 | 10575 | 11122 |
  | **after (`cache-ram 0`)** | 4560 | 4802 | 4824 | 4819 | 4828 | 4835 | 4823 | 4822 | 4825 | 4818 | 4824 | 4820 | 4825 |
  Peak (VmHWM, router + engine): **11,183 MB → 4,906 MB**. Before it was still climbing (~22 MB per clip).
- **Transcripts:** **275/300 the same, 25 differ** — so the earlier note in Task 9 ("transcripts are the
  same either way") was **not exactly right**; said openly. Why: re-running 60 clips with each setting on a fresh
  engine gives **60/60 identical** both times, so each setting repeats exactly; the 25 differences come from the
  cache itself (a new recording re-uses saved pieces of earlier prompts, which shifts the numbers a tiny bit; the
  first 19 clips, before anything was saved, match). Accuracy is the same: WER **9.31 % → 9.37 %** (17 clips scored
  differently: 9 better, 8 worse). A plus for `cache-ram 0`: the same recording now always gives the same text,
  whatever was transcribed before it.
- **Speed:** 4.35 → 4.23 s per clip (no slower; this box, CPU only). Errors: 0 in both runs.
- **For the main session:** keep `cache-ram 0`. On the PX13 the engine would otherwise grow by about 22 MB per
  clip (here 4.6 → 11.1 GB in 300 clips, still climbing; llama-server's default allows up to 8 GB of saved prompts).
  `speech.json`'s note says "same transcripts" — better "same accuracy; with 0 the same recording always gives the
  same text" (your file, not changed by me).
- **Whole engine suite:** `cargo test --no-fail-fast` in `app/engine`: **192 passed, 0 failed** (190 + my 2).
- **📣 Found while testing (not mine, not changed):** the first full run failed once in `download_sample_2500_every_run`
  (its seeds change with the clock). Found the window (956) and the seed: **9392332** — `kind 4 expect_ok false: got
  Err(Network("could not connect"))`. That case's fake server lies about the size **and** fails to connect up to 29 %
  of the time; all 8 tries failed before the lie was seen, so the downloader honestly gave up with "could not
  connect". The download code is right; the generator only accepts "size mismatch" for kind 4. Suggest: accept
  `Network` for kinds 4/5 when `p_open_fail > 0` (as kind 0–3 already do), and add seed 9392332 as a fixed case.
  Passed 3/3 when re-run alone (other windows).
- **Re-run it:** `SPEECH_MODELS_DIR=<models> SPEECH_PRESET_OUT=after.ini cargo test --test speech_memory`, then
  `python3 -I tests/speech_memory_run.py <llama-server> <models> after.ini <fleurs>/ar_eg/test.tsv <fleurs>/ar_eg/test
  300 7 after.jsonl mem_after.jsonl` (and the same with the `cache-ram` line removed from a copy of the preset), then
  `python3 -I tests/speech_memory_run.py compare before.jsonl after.jsonl mem_before.jsonl mem_after.jsonl`.

### Lesson (for LESSONS.md): A cache that never helps only eats memory
1. **Analogy:** a secretary photocopies every letter "in case we need it again". For contracts that come back,
   that saves time. For voice notes, every one is new: the copies are never used, and the cupboard fills until
   there is no room to work. **Real:** llama-server keeps old prompts in memory (`cache-ram`, default up to 8 GB) to
   skip re-reading a prompt that starts the same. A recording's sound is always new, so nothing is re-used; the
   engine only grows. `cache-ram 0` turns the copying off.
2. **Key code** (`app/engine/tests/speech_memory.rs`, shortened):
   ```rust
   fake_installed(&dir);                                        // the model's files at their exact sizes
   let ini = superapp_engine::speech::router_preset(&dir);      // what host.rs writes for the engine
   let s = section(&ini, "speech");                             // only the [speech] part
   let get = |k: &str| s.iter().filter(|(a, _)| a == k).map(|(_, v)| v.as_str()).collect::<Vec<_>>();
   assert_eq!(get("cache-ram"), vec!["0"]);                     // exactly one line, and it is 0
   assert_eq!(get("ctx-size"), vec!["4096"]);
   ```
3. **Safety:** memory: with the key the speech engine can't grow until Windows starts swapping or the engine is
   killed in the middle of Ali's recording. Privacy: everything ran on 127.0.0.1; no recording left the machine.
4. **How it looks:**
   ```
   engine memory (GB)   before ▁▂▃▄▅▅▆▇█  4.6 → 11.1 over 300 clips
                        after  ▁▁▁▁▁▁▁▁▁  4.6 → 4.8 and stays
   ```
5. **Practice task:** open `app/engine/catalog/speech.json`, remove `"cache-ram": "0"`, and run
   `cargo test --test speech_memory`. Read the message; then put the line back.
6. **Terms:** cache / ذاكرة مؤقتة (نسخ محفوظة للاستخدام تاني) · RSS / الذاكرة اللي البرنامج ماسكها فعلاً ·
   preset / ملف الإعدادات الجاهزة · router / الموزّع (اللي بيشغّل الموديل المطلوب) · memory leak-like growth / ذاكرة بتكبر من غير فايدة

## Task 13 — Phone app build probe (Android): 2 of 3 proved here, the APK step blocked by this box's network
- **Status:** ⚠ partly done 2026-12-08, in this cloud box (4 CPUs, not the PX13). Ali asked for Tasks 13–15 on the
  session branch `ccr-f1e0b890-sxka2i` (made from the latest `ccr-7bdf4205-ndo9me`), so this is not on a
  `helper/android-probe` branch; said openly. Files: `app/mobile-probe/` (new) + this file. Nothing in `app/desktop`
  changed; nothing installed on Ali's devices; no workflow files.
- **Short guide for the main session:** `app/mobile-probe/GUIDE.md` (exact versions, commands, times, sizes).
- **Tools installed here (exact):** Android command-line tools `17093898` (sha256 `c71a5ad0…`), `platforms;android-37.0`,
  `build-tools;37.0.0`, `platform-tools`, `ndk;28.2.13676358`, Rust target `aarch64-linux-android` (Rust 1.97.0),
  `@tauri-apps/cli` 2.13.0. sdkmanager download + unzip: **22.6 s**; Rust target 3.2 s.
- **(1) `app/phonelink` cross-compiles for Android ✅** — `cargo build --target aarch64-linux-android`: **55.1 s**
  (iroh 1.6.0, ring 0.17.14 with its C parts built by the NDK clang); `cargo test --no-run` for the same target:
  +2.1 s, all 6 test programs link as `ELF 64-bit … ARM aarch64 … /system/bin/linker64`; release build 1 min 52.9 s.
- **(2) a minimal Tauri 2 app → debug APK ⚠** — `app/mobile-probe/`: one screen, one command `probe_read_qr` that
  calls `superapp_phonelink::pairing::read_qr` on a fixed QR text; tauri 2.13.0 / tauri-build 2.8.0 (the desktop's
  exact versions). `tauri android init`: 0.3 s. `tauri android build --debug --apk --target aarch64`: the **Rust part
  built** (`libsuperapp_mobile_probe_lib.so`, 1 min 29 s), then **Gradle failed**: Maven Central answers
  `429 Too Many Requests` to Gradle for `org.jetbrains.kotlin:kotlin-gradle-plugin-annotations:2.4.21` /
  `kotlin-gradle-plugins-bom:2.4.21` (curl gets the same files fine). 7 tries (one Gradle worker, waits up to
  100 s, the last one about 40 min later): the same file each time. Pointing Gradle at a mirror of Maven Central was **refused by this box's safety
  check**, so I did not do it. Where it stops: the `:buildSrc` plugin download, before any project code. It is
  this box's network, not the project; on the PX13 the same three commands should finish (to confirm).
- **(3) sizes:** `.so` debug 24.9 MB (12.9 MB stripped); release **15.4 MB → 9.3 MB stripped → ≈ 3.5 MB
  compressed** (what the APK would carry). APK size: not measured (step 2). Estimate ≈ 6–8 MB with AndroidX; to be
  measured.
- **Licences — what ships inside the APK:** our Rust code + Rust std + crates (all MIT/Apache-2.0/BSD, as the
  desktop), AndroidX webkit / appcompat / activity-ktx / lifecycle-process and Material (Apache-2.0), the Tauri
  Android glue (MIT/Apache-2.0). **Not** shipped: SDK, NDK, build-tools, Gradle (build tools only). The `.so` links
  only Android's own system libraries (libc, libm, libdl, liblog, libandroid), so no NDK libc++ is bundled.
- **Tests:** `superapp_mobile_probe` has one unit test (`describe()` reads the fixed QR / refuses "hello"); it can't
  run in this box as a desktop test (no GTK libraries here) — said openly; it runs on Windows/the PX13.
- **Open:** APK + its size (Gradle step on a normal network); then the real phone app (React screens in phone mode +
  `superapp_phonelink` as the client).

### Lesson (for LESSONS.md): Building for a phone from a laptop (cross-compiling)
1. **Analogy:** a bakery in Cairo baking bread for a shop in Kuwait: same recipe, but the oven settings and the
   packaging follow Kuwait's rules. **Real:** the laptop (x86-64, Windows/Linux) compiles our Rust code for the
   phone's chip (ARM64, Android). The NDK gives the "oven" (a C compiler and linker for Android); Gradle does the
   "packaging" (the APK, the box Android installs).
2. **Key code** (`app/mobile-probe/src-tauri/src/lib.rs`, shortened):
   ```rust
   #[tauri::command]                                   // the screen can call this by name
   fn probe_read_qr() -> String {
       describe(TEST_QR)                               // the SAME pairing code the laptop uses
   }
   #[cfg_attr(mobile, tauri::mobile_entry_point)]      // on a phone, Android starts the app here
   pub fn run() {
       tauri::Builder::default()
           .invoke_handler(tauri::generate_handler![probe_read_qr])  // only this one command is allowed
           .run(tauri::generate_context!())
           .expect("the probe app could not start");
   }
   ```
   and the one line that makes cross-compiling work:
   `export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER=$NDK/…/aarch64-linux-android24-clang` (the phone's linker).
3. **Safety:** the probe has one command and no file, network or camera permission (`core:default` only). A debug
   APK is signed with a throw-away key; a release key is a secret, never committed. Nothing was installed on
   Ali's phone; installing needs his OK.
4. **How it looks:**
   ```
   app/phonelink (Rust) ──cargo + NDK clang──▶ libsuperapp_mobile_probe_lib.so (ARM64, 9.3 MB)
   ui/index.html ───────────────────────────┐            │
                                            ▼            ▼
                                 Gradle ─▶ app-arm64-debug.apk ─▶ Honor phone
   ```
5. **Practice task:** run `file` on `target/aarch64-linux-android/debug/deps/link_local-*` and on a program built
   for the laptop. What word tells you which chip each one is for?
6. **Terms:** cross-compile / تجميع لجهاز تاني · target / الجهاز المستهدف · NDK / أدوات أندرويد للغات C و Rust ·
   APK / ملف تثبيت التطبيق على أندرويد · linker / الرابط (اللي بيجمّع الأجزاء في ملف واحد) · Gradle / أداة بناء أندرويد

## Task 12 — Large PDFs open fast (measured first; no result changed)
- **Status:** ✅ built and tested in this container 2026-12-08 (not yet on the PX13). Branch `helper/pdf-fast-open`,
  made from `helper/pdf-notes-library` (Task 11) because it changes the same files; said openly.
- **Before → after** (Chrome-printed PDFs, 14 paragraphs a page, Arabic + English; this cloud box's CPU, not the PX13):
  | Pages | Open before | Open after | Answer to the screen before → after |
  |---|---|---|---|
  | 50 | 2.35 s | **0.28 s** | 0.76 MB → 0.06 MB |
  | 200 | 9.06 s | **0.20 s** | 3.04 MB → 0.07 MB |
  | 400 | 18.28 s | **0.25 s** | 6.08 MB → 0.08 MB |
  | 800 | 36.85 s | **0.41 s** | 12.2 MB → 0.09 MB |
  As the app really calls it (a new helper process): 800 pages **38.5 s → 0.59 s**. The rest of the pages are read
  while Ali reads: 40 pages ≈ 1.9 s a step, all 800 within about 40 s, the pages around the one on screen first.
- **What changed and why it gives the same results:**
  1. Opening reads the sentences of the first 4 pages and of every page that has a note (`page_layout(path, want)`);
     each page is read on its own, so a page read later is exactly the page read at once (checked below).
  2. A note is placed at once only when its page is unchanged and its sentence is in its place (find_anchor's own
     first test, `_same_place`); any other note makes the app read every page and run find_anchor as before.
  3. Page sizes and turns come from PDFium without loading each page (2.7 s of the 3.4 s left at 800 pages), and the
     file's index is read once by pypdf instead of three times (`pdf_notes.reader`). A turn that isn't a multiple of
     90 counts as 0, as PDFium does; encrypted or odd files load each page as before.
  4. The screen (`PdfScreen.tsx`): pages near the screen first, then the rest 40 at a time (`layoutToRead`,
     `mergeLayout` in `pdf.ts`); a note, highlight or Read aloud on a page not read yet reads that page first.
     New op `layout_pages` (≤ 200 page numbers, checked in Rust and Python).
- **Numbers:**
  | Test | Cases | Result |
  |---|---|---|
  | Notes land where find_anchor on every page puts them (the 8 change kinds of the notes generator inside PDFs of 1–104 pages, 0–6 more notes) | 10,000 seeds (9,384 cases, 77.1 % shapes; 3,382 opened without reading every page) | **100 %** |
  | Held-out (seeds 9,100,001+) | 9,366 cases (76.4 % shapes) | **100 %** |
  | Real printed PDFs: pages read at open and later = read all at once; notes in the same place (20 % with a changed page, so every page is read) | 604 files, 2,152 pages (4 big + 400 marks copies with turned pages/notes + 200 tables) | **604/604** |
  | Sizes and turns without loading each page = loading each page | 14,929 pages, 10,509 files + odd turns (−90, 450, 45, 89…) | **all equal** |
  | vitest generator `layoutToRead`/`mergeLayout` (near pages first, nothing twice, every page read in ≤ len/40 + 2 steps) | 10,000 + held-out 2,500 | **pass**; whole vitest 316: **315 passed, 1 skipped** |
  | pytest PDF (incl. a 2,500 sample) | — | **19 passed** |
  | `cargo test pdf_app` (incl. `layout_pages` checks) | 6 | **6/6** |
  | Screen (light/dark × 1280/390): the manual opens like a large PDF (page 2 not read) and every page gets read | 4 runs | **all pass** |
- **Said openly:** (a) the first notes run had 34.1 % different shapes because the filler page counts came from short
  fixed lists; the generator now draws them from ranges (77.1 %, every case still passes). (b) The vitest generator
  timed out once at 30 s while the Python runs used the CPU (no wrong answer); its checks are now gathered and asserted
  once per case, with a 180 s limit. (c) The disk filled up during the runs: I deleted my own old generated test
  folders and two Rust build caches (rebuildable), nothing of Ali's.
- **Still open:** Search still reads every page when Ali searches (it is a separate step, not part of opening;
  ~45 ms a page here). Not measured on the PX13.
- **Shared files:** none outside the PDF files (`pdf_app.py`, `pdf_notes.py`, `pdf_app.rs`, `pdf.ts`, `PdfScreen.tsx`,
  tests, the shot script). New: `app/sidecar/pdf/test_pdf_open.py`.

### Lesson (for LESSONS.md): Open the book at the page you need, read the rest while the reader reads
1. **Analogy:** a waiter doesn't cook the whole menu before seating you; he brings the bread at once and cooks the
   rest while you read the menu. **Real:** opening a PDF used to read every page's sentences first (800 pages: 37 s).
   Now it reads the first pages and the pages with Ali's notes (0.4 s), and the screen asks for the rest in steps.
2. **Key code** (`pdf_app.py`, `op_open`, shortened):
   ```python
   want = set(range(min(n, FIRST_PAGES)))           # the pages on screen first
   for x in kept_notes:
       want.add(x["anchor"]["page"])                 # and every page that has a note
   pages = N.page_layout(path, want)                 # the others are None, read later
   notes, pages = place_notes(kept_notes, pages,     # a note whose sentence moved:
                              lambda: N.page_layout(path))  # read every page, exactly as before
   ```
3. **Safety:** results can't change: each page is read the same way whenever it is read, a moved note still searches
   every page, and 20,000 generated cases + 604 real files compare old and new. A page number from the screen is
   checked (≤ 200 numbers, whole numbers) in Rust and again in Python. Nothing leaves the laptop.
4. **How it looks:** nothing new to see; the screen opens at once (`docs/img/pdf_reader_*.png` as before).
5. **Practice task:** in `pdf_app.py` change `FIRST_PAGES` to 1 and run `python3 -I test_pdf_open.py notes 1 300`.
   Do the notes still land in the same place? Why?
6. **Terms:** lazy loading / تحميل عند الحاجة · background / في الخلفية · cache / نسخة محفوظة مؤقتاً ·
   equivalence test / اختبار إن القديم والجديد بيدّوا نفس النتيجة

## Task 11 — PDF notes → a library (combined page S4 / U8: "Notes also to 📚 'Crane manuals' library")
- **Status:** ✅ built and tested in this container 2026-12-08 (not yet on the PX13). Branch `helper/pdf-notes-library`,
  made from `helper/pdf-app` 8a05dab (= the latest `ccr-5c785bb2-q58uk9` 8fb7d5f + my 4 PDF fix commits you haven't
  merged yet): said openly, so this task doesn't clash with those fixes in the same files.
- **What Ali gets:** after Save (Ctrl + S), when the PDF has written notes, the result line shows **"Also add my notes
  to a library…"**. Tapping it **asks first** ("Add my notes to a library? 4 notes from “Operating manual.pdf” go into
  the library, each with its sentence and page, so the chat can find and cite them. Adding again replaces this PDF's
  notes there. Nothing leaves this laptop.", a Library list, **Add to library** / **Not now**). Nothing is written
  before "Add to library". Then: "Added 4 notes to 📚 Crane manuals as “Operating manual (my notes)”. Ask the chat
  and it cites them by page." No library yet → "make one in 📚 Libraries first".
- **How it is built:**
  - `library.py` new op `add_notes`: one **notes book** per PDF ("<name> (my notes)", kind `notes`, keyed by the PDF's
    SHA-256 so adding again **replaces** it, all or nothing). Each note is its own passage `“<sentence>” — my note:
    <words>` on a page whose label is the **PDF's page number**, so the chat's search finds the note itself and cites
    `[Operating manual (my notes), p. 187]`; the citation check and "open the page" (text view, note marked) work as
    for any book. A notes book never shows "file changed" and is never counted "gone" by a watched folder.
  - `pdf_app.py` new op `notes_out`: the kept notes of **this file** (by its own SHA-256, never one the screen says),
    in page order, empty cards left out.
  - `pdf_app.rs` new command `pdf_notes_to_library(id, lib)`: reads `notes_out`, passes on only page / sentence /
    words (`library_spec`, ≤ 5,000 notes, SHA checked), calls the chosen library. The screen never sends note text.
- **Numbers:**
  | Test | Cases | Result |
  |---|---|---|
  | Note → library entry, generator (page, sentence, note text exact; search finds it with the right citation; page opens with it marked; citation check passes; adding again replaces; list/scan) | 10,000 (47,893 notes, 92.2 % different shapes) | **100 %** |
  | Held-out (seeds 9,000,001+) | 10,000 (48,141 notes, 92.3 % shapes) | **100 %** |
  | pytest sample (seeds 5,000,011+) + 3 unit tests | 2,500 | **4/4 pass** |
  | `notes_out` unit test; PDF pytest | — | **16 passed** |
  | Rust `library_spec` test (only page/sentence/words pass; bad SHA, none, > 5,000, PDF refusal) | — | `cargo test pdf_app` **5/5** |
  | Screen (light/dark × 1280/390): offer, ask text, library list, Not now changes nothing, Add → result line | 4 runs | **all pass** (`docs/img/pdf_notes_library_*.png`) |
  | vitest; `tsc` | 314 | **313 passed, 1 skipped**; clean |
  | Whole `cargo test`; library pytest | — | **236 passed, 0 failed** (10 ignored, as before); **9/9** |
- **Said openly (checker / generator fixes, no app change):**
  1. The first 500 cases showed "old notes left" after adding again: my checker looked for passages of the old book
     **number**, and SQLite gives the new notes book that same free number. Checker now compares the notes book's
     passages with exactly the new notes.
  2. "Page opened without the note marked": my test marked the first 200 letters, cutting a word in half; the chat
     marks whole quoted sentences. Generator now marks whole words.
  3. The shape share first counted 52.8 %: its key left out the PDF name and page count the generator varies; with
     them 92.2 %. No case changed.
- **Different from the combined page (said openly):** the page drew the choices as Save options; built as a question
  right after Save, because Task 11 says to ask first each time. "Notes also to 📁 Notes › Cranes" is not built (there
  is no Notes folder yet). In the chat the citation reads `[Operating manual (my notes), p. 187]` (the chat's own chip),
  not a special "🗒 your note" chip; opening it shows the note's text with the words marked, not the PDF page picture.
- **Shared files changed — please review:** `app/sidecar/library/library.py` (+ `add_notes` op, `op_list` file_ok
  for notes, `op_scan` skips notes books), `app/desktop/src-tauri/src/lib.rs` (+1 handler name
  `pdf_app::pdf_notes_to_library`), `app/desktop/src/i18n.ts` (+15 `EN` lines `pdf.lib.*`, `pdf.err.no_notes`,
  `no_library`, `library_full`; English only). New: `app/sidecar/library/test_notes_library.py`.

### Lesson (for LESSONS.md): Notes that the chat can cite like a book page
1. **Analogy:** you write in the margin of a manual, then photocopy those margin notes, each with the line it sits
   next to and the page number, and file the copies in the right binder on the shelf. Anyone looking in that binder
   finds "p. 187: max 18.6 t… — my note: plan 14 t". **Real:** each note becomes a small passage in a library, on a
   "page" labelled with the PDF's page, so the chat's search finds it and cites `[Operating manual (my notes), p. 187]`.
2. **Key code** (`library.py`, `op_add_notes`, shortened):
   ```python
   fp = f"notes:{source}"                          # one notes book per PDF (its SHA-256)
   with db:                                        # all or nothing
       if old: delete old book and its search words  # adding again replaces, never doubles
       title = unique_title(db, notes_title(name))  # "Operating manual (my notes)"
       for i, page in enumerate(sorted(pages), 1):
           insert page (label = str(page))          # the PDF's own page number = what is cited
           for ptxt in pages[page]:                 # one passage per note: “sentence” — my note: words
               insert passage + its search words
   ```
3. **Safety:** it writes into Ali's library, so the app **asks first** every time; "Not now" changes nothing. The
   screen sends only a short file id and the library's id; Rust and Python read the notes from the store by the file's
   own fingerprint. Only page, sentence and words reach the library (no paths). All or nothing: a failure leaves the
   old notes as they were. Nothing leaves the laptop.
4. **How it looks:** `docs/img/pdf_notes_library_light_1280.png`, `pdf_notes_library_dark_390.png`.
5. **Practice task:** in `test_notes_library.py`, run `python3 -I test_notes_library.py run 1 200`. Then change
   `NOTE_SAYS` in `library.py` to `" — note: "` and run again: which checks fail, and why is that good?
6. **Terms:** library / مكتبة · passage / فقرة · citation / الإشارة للمصدر · all or nothing (transaction) /
   يا كله يا بلاش · fingerprint (SHA-256) / بصمة الملف · ask first / استأذن الأول

## Task 10 — PDF: the ⏳ re-runs finished (numbers in the PDF entry below)
- **Status:** ✅ done 2026-12-08. Branch `helper/pdf-app`, merged with the latest `ccr-5c785bb2-q58uk9` (8fb7d5f; your
  `tag_made`, preview date and "Typed" changes kept; one screenshot clash → yours taken, then all re-made).
- **📣 Not yet merged on your side:** 4 commits after f4d6b36 (456286a, bbecc59: real fixes found by the marks run, in
  `pdf_app.py`, `pdf_notes.py`, `library.py` `split_lines`, `pdf.ts`/`PdfScreen.tsx` sizing; each with a regression test).
- **Numbers (details and fixes said openly in the PDF entry):** marks 92.75 % → **100 %** (10,000) and **100 %** on a
  fresh held-out 2,500; PDF → Word **40/40** + fresh held-out **80/80**; tables **100 %** on 10,000 + fresh held-out
  10,000; library tests **9/9**; weight ~180 KB source, ≈ 6 s per Word file with its LibreOffice check (this box).
- **After the merge:** `tsc` clean; vitest **313 passed, 1 skipped**; PDF pytest **15 passed**; `cargo test pdf_app`
  **4/4**; screen checks light/dark × 1280/390 **all pass**.

## PDF app — steps 2 and 3 of 3: PDF → Word / Excel, and the PDF screen (Ali's R5 W5 N5 E4 C3 C4)
- **Status:** ✅ built and tested in this container (2026-12-08). Not yet run on the PX13 (Windows + Edge's engine):
  see "Still open".
- **📣 Main session: PDF step 2 (Task 4) is done** and step 3 (Task 8) is built. Branch `helper/pdf-app`, now made
  from the latest `ccr-5c785bb2-q58uk9` (2092000) with my work merged on top (one small import clash in `App.tsx`,
  solved by keeping both lines). Screenshots: `docs/img/pdf_*.png` (EN, light + dark, 1280 + 390).
- **How I read U6 and U7 (for MOCKUPS.md).** Ali did not answer U6/U7 one by one; his answer to the combined page was
  "OK build the PDF app exactly like the combined page", so I read both as "yes, as the page says":
  - **U6** (his N5 note: "they can be next to its sentence and given space if u understand what I mean") = the page
    moves over and the margin grows, so notes never cover the text; a long note pushes the next one down; on the phone
    each note sits under its sentence. **Built exactly that.**
  - **U7** (his R5 note: "when I open them next time it has the notes written neatly") = everything comes back in
    the same place, typed notes in tidy boxes, **and** handwriting also shown as neat typed text. **Built: the first
    two. NOT built: handwriting → typed text**, because the app has no handwriting reader yet (it needs a model; that
    is a download + a licence check = Ali's decision). Draw keeps his ink as it is. ⚠ This is the one part of U1–U12
    not built; please ask Ali if he wants it later (a handwriting model would be its own task).
  - Said late, openly: Task 8 asked for this paragraph *before* the screen work; I read the tasks file after the
    screen was mostly built, so it comes with the results instead.
- **What Ali gets (his words → what was built):**
  - R5 "like Microsoft Edge": a 📄 **PDF** screen with tabs on top and ONE toolbar in Edge's order: Contents, Search,
    − zoom +, Rotate, Page view, Read aloud | Highlight, Draw, Erase, Add text | Fill, Sign, Note | ✦ Ask, Organise,
    Convert | Save, ⋯. Edge's keys: Ctrl + F, Ctrl + S, Ctrl + P, Ctrl + / Ctrl − and Ctrl + scroll. On a narrower
    window the reading buttons keep only their icons (name on hover); on a phone the rest go into ⋯.
  - R5 "edit and write and sign, everything": highlight (follows the text lines), pen, erase, typed text, **cover and
    retype printed text** (white box + new words), form boxes filled in place (Fill jumps to the next empty box),
    signature drawn once (kept on this laptop) and placed with a tap, company stamp.
  - R5 "save notes and when I open them next time it has the notes written neatly": every change is kept at once by
    the PDF's fingerprint; opening the same PDF again shows "Opened again · restored 3 notes, 1 highlight from
    10-12-2026" and everything comes back in its place.
  - N5 "next to its sentence and given space": tap a sentence with 🗒 Note on; the card sits in a margin beside that
    sentence (same rule `notes_layout.js` as the saved copy), with a thin line to it; the page zooms so page + margin
    fit side by side and a note never covers text. On a phone each note sits under its sentence with the sentence quoted.
  - Save (Ctrl + S) makes a NEW file "<name> (edited).pdf" in Documents\Super App\PDF: form values, the notes margin,
    then the marks; each page's own drawing kept byte for byte; checked by pictures; the original's SHA-256 checked
    before and after. Open / Show in folder.
  - E4 Organise: page grid (drag, move earlier/later, turn, delete) → "Save as new file"; Merge, Split (e.g. 1-3, 4-6),
    Compress, Pictures → PDF, Page numbers, Password (AES-256). Every result is a new, checked file.
  - C3 + C4 Convert: PDF → Word with a per-page layout score; Tables → Excel with real formulas, checked by LibreOffice.
    If LibreOffice isn't on the laptop, the same "Get LibreOffice" card as the chat asks first.
  - ✦ Ask: the open PDF is added to the chat's files (like 📎) and the app switches to the chat.
- **How it is built (safety):** the screen never holds a path. Ali picks with Windows' own picker; Rust
  (`pdf_app.rs`) gives each file a short id; the screen asks `pdf_call(op, ids, args)`; Rust keeps only that op's
  allowed settings (a whitelist) and adds where things go itself (notes store, Documents\Super App\PDF, the browser,
  LibreOffice). A new file gets an id only if it is inside Documents\Super App\PDF. `pdf_app.py` checks every mark and
  note it is given (kinds, numbers, colours, PNG/JPEG signatures only, sizes) and never raises.
- **Files:** new `app/sidecar/pdf/{pdf_app.py, test_pdf_app.py, pdf_word.py, pdf_tables.py, test_pdf_word.py,
  notes_layout.d.ts}`, `app/desktop/src-tauri/src/pdf_app.rs`, `app/desktop/src/{pdf.ts, PdfScreen.tsx}`,
  `app/desktop/tests/pdf.test.ts`, `app/desktop/scripts/shot_pdf_app.cjs`.
- **Shared files changed — main session please review (all small):**
  1. `app/sidecar/library/library.py` (`pdf_page_text`, the one PDF reader): ligature order by storage direction;
     word breaks at a real gap after a joining letter, after ة, and between a digit and an Arabic letter; a piece of a
     line handed over late joins up to 2 lines back; a stored space with only one neighbour counts only when that
     neighbour is next to the gap ("عارضة" was read "عار ضة"). Last change (this push): `split_lines` cuts a line only when the letter heights no longer overlap, so a
     final ي hanging below the line stays in its word. Library tests after it: **9/9**.
  2. `app/sidecar/pdf/pdf_notes.py`: turned pages are read and saved upright (`_upright`, its own-area boxes turned
     too), so notes and marks work on them. Saved copies now also store how many page objects
     were the PDF's own (`objs`), and the own text is read with our drawings taken off in memory (`_own_textpage`), so
     the reading order of a turned page can't be changed by our own marks. Notes + app unit tests: **12/12**.
  3. `app/desktop/src-tauri/src/lib.rs`: **6 lines**: `pub mod pdf_app;`, one setup call `pdf_app::manage(...)`, and
     4 command names in `generate_handler!` (`pdf_pick`, `pdf_call`, `pdf_open_made`, `pdf_to_chat`). Task 8 allowed
     "one shared line"; a command can't be registered from outside that list, so it is the smallest I could make it.
     Everything else (setup, ✦ Ask → chat files) lives in `pdf_app.rs`.
  4. `app/desktop/src/App.tsx`: **7 lines**: the import, `"pdf"` in `Feature`, the icon, the 📄 PDF feature button
     and the screen branch. Not in Task 8's list but the screen can't be reached without it.
  5. `app/desktop/src/i18n.ts`: ~125 new `EN` lines `pdf.*` + `feat.pdf` (allowed; English only, no line removed).
  6. `app/desktop/vite.config.ts`: 1 line, `server.fs.allow` adds `../sidecar/pdf`, so the screen imports the one
     margin rule `notes_layout.js` that `pdf_notes.py` also uses (no copy that could drift). Not in the list; if you'd
     rather not, the other way is a copy under `src/` plus a test that the two files match.
  - Not changed any more: `styles.css` (PDF styles are in the new `src/pdf.css`) and `ChatScreen.tsx` (the
    "Get LibreOffice" card for the PDF screen is the new `src/PdfOffice.tsx`, same look, same `office.ts`).
- **Task 4 (step 2) differs from the tasks file — said openly:**
  - Task 4 asked for "two different readers convert each page". Built instead (as the OK'd combined page, W5, says):
    **one reader** (`pdf_page_text` + PDFium boxes) with a **check-and-fix loop**: every page of the Word file is
    printed back and compared with the PDF page (words, order, place); a page that fails is redone in the safer
    layout and the score shows on screen.
  - **LibreOffice (MPL-2.0) is not a converter** here, as Task 4 said; it is used only as the **page checker** (it
    prints the made .docx/.xlsx back to pictures/values), which the app already offers through DOC-U4 ("Get
    LibreOffice"). Without it, Word still converts; only the check is skipped and the screen says so.
  - The test generator builds PDFs by **printing HTML with Chrome**, not reportlab (no new library; Chrome prints Arabic
    shaping and right-to-left like the PDFs Ali gets). 10,000 cases + held-out + a 2,500 pytest sample, as asked.
  - Weight and speed: the new PDF code is ~180 KB of source; speed in this container: 80 Word files in 120 s with 4
    at once ≈ **6 s per file** including the LibreOffice page check (PX13 not measured yet); 10,000 table cases in
    ~295 s. No new library (python-docx MIT, openpyxl MIT, pypdfium2 Apache-2.0/BSD-3, pypdf BSD-3 were already in the app).
- **Numbers:**
  | Test | Cases | Result |
  |---|---|---|
  | Tables found + cells, generator | 10,000 (94.5 % different shapes, 18,985 tables, 200 with LibreOffice) | 99.98 % → **100 %** |
  | Tables, held-out (seeds 2,000,001+) | 10,000 | **99.99 %** (1 failure → reader fix) |
  | Tables, 2nd held-out after that fix (3,000,001+) | 10,000 | **99.98 %** (2 failures → 2 table fixes) |
  | Tables, 3rd held-out after those (4,000,001+) | 10,000 (94.1 % shapes) | **100 %** |
  | PDF → Word, own check / independent check (before the last reader fix) | 40 / 40 | **40/40**, **40/40** |
  | PDF → Word, held-out (before the last reader fix) | 80 | **78/80** (both: the checker, see below) |
  | PDF → Word again after the reader fix: 40 / fresh held-out (seeds 8,000,001+) | 40 / 80 | **40/40**, **80/80** (independent check). The app's own page check passed 78/80: on 2 pages it asked for one more fix round than needed (stricter, never looser), so those pages came out in the safer layout |
  | Tables again after the reader fix: same 10,000 / fresh held-out (8,000,001+) | 10,000 / 10,000 (94.5 % / 94.0 % shapes) | **100 %**, **100 %** |
  | Screen helpers (anchors = Python's, lane, erase, organise) | 16 tests: 3 × 10,000 generated + held-out seeds 5,000,001 / 5,000,003 (2 × 2,500) | **all pass** |
  | Whole vitest suite after the merge | 311 | **310 passed, 1 skipped** (as before) |
  | Screen in the browser (light/dark × 1280/390) | 4 runs, ~25 checks each | **all pass** |
  | Saved copy with marks, 1st run: generator / held-out | 10,000 (seeds 1+) / 2,500 (5,000,001+) | 92.75 % / 91.84 % → bugs fixed (below) |
  | 2nd run after the fixes, fresh held-out 6,000,001+ | 10,000 / 2,500 | 99.92 % / 99.92 % → the last 10 fixed |
  | 3rd run, fresh held-out 7,000,001+ | 10,000 (37,222 marks, 5,925 turned pages, 2,668 with notes; 99.9 % shapes) / 2,500 (100 % shapes) | **100 %** / **100 %** |
  | Whole vitest suite at the end | 314 | **313 passed, 1 skipped**; `tsc` clean; screen checks (light/dark × 1280/390) all pass |
  | Rust `pdf_app` unit tests + whole `cargo test` | 4 | **4/4**; whole `cargo test` after the merge: **234 passed, 0 failed** (10 ignored, as before) |
- **Said openly:**
  - Marks bugs found by the generator and fixed in the app (each with a regression test): a page with no notes made
    the check crash; a hanging final ي was split off its word; our layer's letters were read mixed into the page's own
    text; typed text wrapped differently in the saved copy than on screen (now `white-space:pre`, one sizing rule
    `textRect`/`coverSize` in `pdf.ts`); marks were drawn in a different order than made.
  - Generator fixes (said openly): it made typed text and cover boxes in sizes the screen never makes; it now sizes
    them with the screen's own rule. The "different shapes" number first counted only the page layout (9.3 %); it now
    counts the real shape of each case (layout, turn, which marks on which page, note) = 99.9 %.
  - Checker fixes (said openly): a mark hidden under a later white cover was counted as "not drawn"; it is now only
    checked when ≥ 50 % of it is still visible. Turned pages with sideways text: the checker can't build lines from
    sideways letters, so it compares in PDFium's order there.
  - Checker fix (marks): the picture check cropped every page to its own-area box; on pages whose own box is the
    whole page it cut wrongly. It now crops only when the own box differs from the page. Said here because it is a
    change to the checker, not to the app.
  - The PDF is shown with **PDFium pictures** (the engine the checks already use) and written with **pypdf**, not
    pdf.js / pdf-lib as the combined page said. Same result, one engine less, no new library.
  - Checker fix (Word): a word broken with "-" at a line end in the PDF was counted as two words; the checker now joins
    them. This explains the 2 held-out "failures"; the Word files themselves were right.
  - Table generator: none changed. The two table fixes after the 2nd held-out are real bugs (a header cut into two
    pieces on one baseline; a table's last two identical rows at the top of the next page were dropped).
  - The preview pictures in the screenshots are the screen's labelled stand-in ("Example page (preview)"), not a real
    PDF; the real path (Rust → Python) is tested separately.
- **Still open (honest):** not run on Windows / the PX13 yet (Edge's engine prints the layers; WebView2's print and
  speech voices untested). Notes for the AI ("send notes to a Notes folder / library", combined page S4) are not
  built: there is no Notes folder yet; ✦ Ask gives the whole PDF to the chat instead. Dropping a PDF on the window adds
  it to the chat, not to the PDF screen. Handwritten notes are not turned into typed text (no handwriting reader in
  the app yet): Draw keeps the ink. Rotate turns the view only (Organise → Turn makes a turned copy). Large PDFs
  (400+ pages) open slowly: the sentences of every page are read on open (to be measured on the PX13).

### Lesson (for LESSONS.md): One screen, many tools, and the screen never touches a file
1. **Analogy:** a bank teller window. You (the screen) never walk into the vault; you hand a slip "account 7, take
   out 100" and the teller (Rust) checks the slip, fetches from the right drawer and hands back the result. You can't
   write "the vault next door" on the slip: the teller only reads the boxes the slip has.
   **Real:** the PDF screen only knows short ids ("f1"); Rust keeps the real paths and allows each op only its own
   few settings; Python does the work and checks it.
2. **Key code** (`pdf_app.rs`, `build_spec`, shortened):
   ```rust
   let allowed = OPS.iter().find(|(o, _)| *o == op).map(|(_, a)| *a).ok_or("op")?; // unknown op → refused
   for k in allowed {                                    // only this op's own settings pass
       if let Some(v) = a.get(*k) { s.insert((*k).to_string(), v.clone()); }
   }
   if let Some(v) = s.get("sha") { if !sha_ok(v) { return Err("sha".into()); } } // 64 hex letters, no "../"
   s.insert("path".into(), p(&files[0]));                 // the real path: from Rust's own list, never the screen
   s.insert("out_dir".into(), p(&desk.out_dir));          // Documents\Super App\PDF, set by Rust only
   ```
3. **Safety:** a screen bug or a strange PDF can't make the app write outside Documents\Super App\PDF or read a file
   Ali didn't pick; Save never overwrites (a free name each time) and the original's fingerprint is checked; a new
   file that fails its picture check is deleted. Signatures stay on this laptop. Nothing is sent anywhere.
4. **How it looks:** `docs/img/pdf_reader_light_1280.png` (notes beside their sentences),
   `pdf_fill_dark_1280.png` (the permit), `pdf_organise_light_390.png` (phone), `pdf_convert_light_1280.png`.
5. **Practice task:** in `pdf_app.rs`, add `"numbers"` the setting `"start"` (the first page number). Run
   `cargo test pdf_app` — which test shows the setting now passes, and which would fail if you forgot it in `OPS`?
6. **Terms:** whitelist / قايمة المسموح بيه بس · id / رقم تعريف قصير · sandbox / مكان معزول · layer / طبقة فوق الصفحة ·
   fingerprint (SHA-256) / بصمة الملف · fit width / على قد عرض الشاشة · held-out / حالات جديدة محدش شافها.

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

## Task 9 — "Not sure" per language: measured, nothing changed (Ali picks)
- **Status:** ✅ measured 2026-12-08. `transcribe.py` NOT changed. Branch `helper/sure-per-language`. No new download:
  600 more Arabic clips from the ar_eg **train** set already on disk (seed 9), same model and server as Task 1.
- **How:** Arabic now 900 clips (300 test + 600 train; WER 11.40 %, 79 bad, 311 good), English 300 (as Task 1).
  Each language split in half: **tune** (pick) / **held-out** (only checked after). Same rule as Task 1: catch the
  most bad lines (WER ≥ 30 %) with ≤ 10 % good lines (WER ≤ 5 %) flagged on tune. `python3 -I sure_pick.py
  cal_ar_eg.jsonl cal_en_us.jsonl cal9_ar_train.jsonl` prints every row below.
- **Results on held-out (the honest number):**
  | Option | Arabic: bad caught | Arabic: good flagged | English: good flagged |
  |---|---|---|---|
  | Before Task 1 (−0.35 / 0.12) | 1/39 = 2.6 % | 0 % | 0 % |
  | A · today, one shared (−0.06 / 0.04) | 36/39 = **92.3 %** | 27/160 = **16.9 %** | 3/98 = 3.1 % |
  | A2 · one shared, re-picked with the new clips (−0.06 / 0.07) | 36/39 = 92.3 % | 27/160 = 16.9 % | 3/98 = 3.1 % |
  | **B · Arabic its own (−0.07 / 0.04), English stays (−0.06 / 0.04) — Recommended** | 33/39 = **84.6 %** | 13/160 = **8.1 %** | 3/98 = 3.1 % |
  | C · both their own (ar −0.07 / 0.04, en −0.08 / 0.06) | 33/39 = 84.6 % | 13/160 = 8.1 % | 2/98 = 2.0 % |
  (tune: A ar 38/40 caught, 11.3 % flagged; B ar 35/40, 7.3 %.)
- **What it means for Ali:** with A, about **1 good Arabic line in 6** is coloured "not sure"; with B about **1 in 12**,
  but 3 more bad lines in 39 slip through uncoloured (still shown, just not marked). A already breaks the 10 % rule on
  Arabic held-out; B keeps it.
- **Why B and not C:** English has only **1** bad clip in 300, so its own pick is tuned on one example; the 3.1 % →
  2.0 % gain is 1 line in 98. Keep English as it is until there are more bad English clips.
- **If Ali picks B:** in `transcribe.py` the two numbers become a small table by language (ar: −0.07 / 0.04, other:
  −0.06 / 0.04), plus a test. That is the main session's file; I did not change it.
- **📣 For the main session (found while measuring, not changed):** the speech server grew to **13.7 GB** and was
  killed by the memory limit after ~180 clips in a row. Restarted with `-c 4096 -np 1 --cache-ram 0` it stayed at
  **4.8 GB** for 420 clips. `app/engine/catalog/speech.json` sets `ctx-size 4096` but not `cache-ram` (llama-server's
  default keeps up to 8 GB of old prompts). Worth adding `cache-ram` (e.g. 0 or 512) for speech on the PX13's
  memory; measure there first. Transcripts are the same either way (the cache only saves re-reading).
- **Said openly:** the 600 new clips were run in two parts because of that crash (same seed, the script resumes where
  it stopped; no clip run twice). Speed here 4.7 s per Arabic clip, CPU in this cloud box, not the PX13.

### Lesson (for LESSONS.md): One ruler for two languages is too strict for one and too loose for the other
1. **Analogy:** a teacher marks "check this" on any answer written in shaky handwriting. One pupil always writes
   shakily, even when right, so half his good answers get the mark; the other's never do. Fairer: learn each pupil's
   normal handwriting first. **Real:** the speech model is naturally less confident in Egyptian Arabic, so a single
   confidence line marks many correct Arabic lines "not sure". A separate line per language fixes that.
2. **Key code** (`sure_pick.py`, shortened):
   ```python
   half = len(per) // 2 if "train" in path else 150      # first half picks, second half stays hidden
   sets[lang] = (t + [c for c in per if c["i"] < half],    # tune: used to choose the numbers
                 h + [c for c in per if c["i"] >= half])   # held-out: only checked afterwards
   per = {lang: pick(t) for lang, (t, h) in sets.items()}  # one (mean, low) pair per language
   print(show(f"held-out {lang} ", h, *th[lang]))          # the honest number: the hidden half
   ```
3. **Safety:** nothing leaves the laptop (clips and model are local); only measured, the app is unchanged until Ali
   picks; numbers on the hidden half, never re-picked after seeing it.
4. **How it looks:** a transcript where fewer correct Arabic lines are coral ("not sure"): today 27 of 160 good lines,
   with B 13 of 160.
5. **Practice task:** run `sure_pick.py` with only `cal_en_us.jsonl`. Why does it say almost nothing useful about
   English? (Hint: count the bad lines.)
6. **Terms:** threshold / الحد الفاصل · false alarm / إنذار كدّاب · held-out set / عينة مخبّية للاختبار ·
   calibration / ضبط المقياس · memory limit / سقف الذاكرة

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

### Not sure re-check (main session, 2026-12-08)
Ali asked to improve the "not sure" marks ("1 in 5 good Arabic lines flagged"). Re-ran the real speech model
(Qwen3-ASR-1.7B Q8_0, llama-server b12966, CPU) on more FLEURS clips and kept every token's score
(`sure_runs.py`), then tried every pair of 7 measures with one cut-off each (`sure_check.py`).
Rules were picked on the tune set only (Arabic train 700 clips + English test i<150), then checked once on
held-out (Arabic test 428 clips + English test i>=150). 0 clips failed to run.

| Rule | Arabic held-out: bad caught | Arabic: good flagged | English held-out: good flagged |
|---|---|---|---|
| Now (mean >= -0.06, low <= 0.04) | 26/27 (96.3 %) | 23/195 (11.8 %) | 3/98 (3.1 %) |
| Best equal-weight pick (mean >= -0.07, wlow <= 0.09) | 25/27 (92.6 %) | 12/195 (6.2 %) | — |
| Best that catches as many bad lines as now | same as now | same as now | — |

Decision: **keep the rule.** The "19.7 %" came from 150 clips; on 428 held-out clips it is 11.8 %.
Every rule that flags fewer good lines misses more bad ones, and a missed wrong line is worse than an extra
coral line. English had only 1 bad clip in 300, too few to fit its own rule, so it stays on the same one.
Next ways to do better (not built): marking single words rather than whole lines (needs a mock-up), and the
PX13 run with Ali's own voice notes.

### Speech accuracy and word marks (W) (main session, 2026-12-08)
Ali: "make it as accurate as possible so we don't need these things often", then A + W (NS-U1–U6 OK).
Same engine and clips as above (FLEURS ar_eg, Egyptian speakers; train 300 = tune, test 428 = held-out).

**Accuracy (train 300, word error rate over all words; "bad" = clip WER >= 30 %):**

| Option | WER | bad clips | time per clip |
|---|---|---|---|
| Now: Qwen3-ASR-1.7B Q8_0 | **11.41 %** | 23 | 5.5 s |
| Arabic-dialect fine-tune (`oddadmix/qwen3-asr-1.7b-arabic-dialectal-v2`, Q8_0) | 13.02 % | 36 | about the same |
| Now + hint "كلام باللهجة المصرية." | 11.77 % | 25 | about the same |
| Now, BF16 (no shrinking) | 11.43 % | 22 | 8.1 s |

Decision: **keep the current model.** The dialect model was worse on 106 clips and better on 60; the hint
didn't help; BF16 has the same accuracy and is 47 % slower. Held-out (test 428) with the current model: **9.35 %**.
The next real gain needs Ali's own voice notes on the PX13 (and Jais-ASR, which needs its makers' engine).

**W: mark the most doubtful words inside coral lines** (`transcribe.py` `word_scores`, `doubt_words`).
Rule picked on tune only (`sure_words.py`, needs >= 50 % of marks on real mistakes): at most 2 words, each under
a 75 % chance. Checked once on held-out:

| Held-out (428 clips) | max 2 under 75 % (built) | max 1 under 50 % |
|---|---|---|
| coral lines with a mistake where a marked word IS the mistake | **138/153 = 90.2 %** | 96/153 = 62.7 % (37 get no mark) |
| marks that sit on a wrong word | 188/332 = 56.6 % | 96/127 = 75.6 % |
| coral lines with no mistake that still get a mark | 18/18 | 11/18 |

Through the app's own function on the same 428 clips: 171 coral lines; the model's words lined up with the
text in 171/171 (0 mismatches), so every coral line got its mark(s). In practice NS-U4 ("no mark when no word
stands out") rarely fires, because a line is coral when some of its words are low. Honest reading: in 9 of 10
coral lines that really have a mistake, a mark sits on the mistake; about 4 in 10 marks sit on a right word
(often next to the mistake). The stricter variant is right more often per mark, but leaves 1 in 4 wrong lines
with no mark, so the tune pick stays.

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
