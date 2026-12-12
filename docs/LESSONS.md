# Learn while building — lessons

One lesson for every feature or fix, newest at the bottom. The format is in `CLAUDE.md`.

## Lesson 1 — Handoff notes between sessions (ملاحظة التسليم بين الجلسات)

**1. What and why.** Think of a crane operator handing over at the end of a shift. He writes in the logbook (دفتر الوردية): what was lifted, what's broken, and what the next shift must do first. Without it, the next operator wastes an hour finding out, or makes a dangerous guess.
Every Claude session (جلسة) starts with **no memory** of the last one. `HANDOFF.md` is that logbook. The first thing each session does is read it, and the last thing it does is write a new entry at the top.

**2. The key "code".** This is the template, a Markdown file (ملف ماركداون):
```
### 2026-12-02 — title          ← date + one line: easy to scan
- **Done:** ...                   ← what's finished, with file paths
- **Not done / blocked:** ...     ← honest: what's left and why
- **Waiting on Ali:** ...         ← decisions only you can make
- **Next step:** ...              ← the exact first move for next time
- **Lesson:** ...                 ← link to the lesson here
```
The rule in `CLAUDE.md` makes each session read it first and update it last.

**3. Safety.** A handoff note is committed to Git (جيت), so **never** write secrets in it: no passwords, API keys or tokens. Write "the key is saved in LM Studio settings", never the key itself. Be honest too: if something isn't confirmed (like the PX13 setup), write "unknown", not "done". A false "done" makes the next session build on something broken.

**4. Practice (Lesson 1).** Open `HANDOFF.md` and read the newest entry. Answer its four "Waiting on Ali" questions in your next message, then watch the next session use your answers.

## Lesson 2 — Why MoE models fit this laptop (ليه موديلات الـ MoE مناسبة للابتوب)

**1. What and why.** Picture a big crane company with 120 workers. For each job you don't send all 120: a dispatcher (الموزّع) sends the 10 specialists that job needs. The company is big and knows a lot, but each job is fast and cheap.
A **MoE model (خليط خبراء)** works the same way. gpt-oss-120b has ~120B weights, but each word only uses a small part of them. The PX13 has **a lot of memory, but not very fast memory**, so a big MoE model fits and still answers fast. A **dense model (موديل كثيف)** uses *all* its weights for every word, so a dense 70B crawls at ~5 words/s.

**2. The key "code".** This is how to read a model's file name (اسم الملف):
```
Qwen3.6-35B-A3B-Q4_K_M.gguf
Qwen3.6     ← family and version
35B         ← total size: 35 billion weights (بالمليار)
A3B         ← Active 3B: only 3B are used per word → fast
Q4_K_M      ← quantization (ضغط): 4 bits per weight → ~4× smaller
.gguf       ← the file format LM Studio / llama.cpp reads
```
Rule of thumb: file size ≈ total B × bits ÷ 8. So 35 × 4.5 ÷ 8 ≈ 20 GB.

**3. Safety.** Only download models from known publishers on Hugging Face (Qwen, Google, OpenAI, lmstudio-community, unsloth), and check the **licence** before using a model for the company. Apache-2.0 and MIT are safe; "non-commercial" is not. Don't load a model bigger than your GPU memory: Windows will start swapping and freeze. That's why the Super App will add up model sizes **in code** before loading.

**4. Practice.** In LM Studio's search, find `gpt-oss-120b`. Read its name, and use the rule of thumb to guess its size before you look. Then check the real size it shows. How close were you?

## Lesson 3 — The engine that never sleeps (المحرك اللي عمره ما ينام)

**1. What and why.** Think of a crane site foreman (ريّس الموقع). He checks the crane every few minutes. If the engine stalls, he restarts it, then waits a little longer each time before trying again, so he doesn't wear it out. If it stalls 5 times in 10 minutes, he stops and calls the engineer instead of trying forever. Before a heavy lift he works out the load in exact numbers, not by eye.
Our **supervisor (المشرف)** does the same for the AI server (سيرفر الذكاء الاصطناعي):
- it checks `/health` (فحص الصحة),
- it restarts after 1 s, 2 s, 4 s … (backoff / انتظار متزايد),
- it gives up and tells you after too many crashes.

The **memory planner (مخطط الذاكرة)** works out in exact megabytes which models to unload before loading a new one.

**2. The key code** (`app/engine/src/memory.rs`, shortened):
```rust
let fits = |used: u64| used.saturating_add(want.size_mb) <= usable; // exact check, no overflow
if fits(used) { return Ok(Vec::new()); }                  // enough room: unload nothing
let mut candidates: Vec<&Loaded> =
    loaded.iter().filter(|m| !m.pinned).collect();         // never touch pinned models (the brain)
candidates.sort_by(|a, b| a.last_used.cmp(&b.last_used));  // oldest-used first (LRU)
for m in candidates {
    if fits(used) { break; }                               // stop as soon as it fits: no extra unloads
    used = used.saturating_sub(m.size_mb);                 // count what stays in use
    out.push(m.id.clone());
}
if fits(used) { Ok(out) } else { Err(PinnedInTheWay {..}) } // honest "no", never a guess
```

**3. Safety.**
- **Data:** the server listens only on `127.0.0.1` (this laptop), never the network.
- **Reliability:** every stopped process is "reaped" (`wait()`), so no ghost processes pile up.
- **Exact numbers:** `saturating_add` / `saturating_sub` can't overflow, even with impossible sizes.
- **Not hiding problems:** after too many crashes it stops and reports instead of looping forever in the background.
- **The bug the tests caught:** when memory was already over budget, the old code thought "free = 0" and approved a plan that didn't fit. Counting what is **used** fixed it.

**4. How it looks.**
```
check ─ok─ check ─ok─ check ─✗ crash
                               └─ wait 1 s → start → ok … ✗ → wait 2 s → start … ✗ ×5 → STOP + tell Ali
```

**5. Practice.** Open `app/engine/tests/generators.rs` and find `team_p_real_sizes`. Change `gb(4.0)` (the small model) to `gb(11.0)` and guess: will it fit, or must something be unloaded? (Hint: 96 GB − 4 GB reserve − 75.8 − 0.9 − 5.5 GB.) Then ask Claude to run `cargo test` and see if you were right.

**6. Terms.**
- supervisor / المشرف
- health check / فحص الصحة
- backoff / انتظار متزايد
- crash loop / وقوع متكرر
- pinned / مثبّت
- least recently used (LRU) / الأقدم استعمالًا
- overflow / تعدّي الحد
- oracle (in tests) / الإجابة المرجعية
- held-out set / مجموعة اختبار محجوزة

## Lesson 4 — The app window that watches the engine (شاشة البرنامج اللي بتراقب المحرك)

**1. What and why.** Think of the crane cab's dashboard (تابلوه الكابينة). The engine runs under the cab, out of sight. The dashboard doesn't run the engine; it only shows one honest light ("ready", "restarting", "stopped") and the load on the gauge. And when the operator gets out and locks the cab, the engine must switch off too, so it doesn't burn fuel all night.
Our app has two halves:
- the **Rust side (الجزء الخلفي)** starts the AI server in a **background thread (خيط في الخلفية)**, with no black console window;
- the **screen (الواجهة)**, made with React, asks every 2 seconds "how is the engine?" through a **command (أمر)** called `engine_status`.

Which light to show is decided by code in one shared place (`status.rs`), so every screen shows the same truth. When the window closes, the app flips a **stop switch (مفتاح إيقاف)** and the server stops with it. On Windows a **job object (مجموعة عمليات)** makes Windows itself close the server if the app crashes, so the ~76 GB of model memory always comes back.

**2. The key code** (`app/desktop/src-tauri/src/lib.rs` and `host.rs`, shortened):
```rust
#[tauri::command]                                   // the screen can call this by name
fn engine_status(host: State<'_, EngineHost>) -> StatusOut {
    host.status()                                    // just reads numbers: cheap every 2 s
}
// at start-up:
let program = find_server(env, data_dir, exe_dir);   // look in 3 places, in a fixed order
let host = EngineHost::new(program, extra, budget);
host.start();                                        // supervisor in a background thread
app.manage(host);                                    // share it with the commands
// when the app closes:
if let RunEvent::Exit = event { app.state::<EngineHost>().shutdown(); } // flip stop switch, wait
// status counts only the current run, so "Try again" really starts fresh:
let only = &events[run_from.min(events.len())..];    // .min() → a bad index can't crash the app
```

**3. Safety.**
- **Permissions:** the screen gets Tauri's basic features only (`capabilities/default.json`). It can't read files, run programs or use the internet. It can only ask for the engine's status and press "Try again".
- **Privacy:** the server listens only on `127.0.0.1`, and the fonts are inside the app, so nothing is loaded from the internet.
- **Memory (money for this laptop):** closing the app stops the server (tested: 109 ms, 0 servers left over). A hard crash on Windows is covered by the job object.
- **Honesty:** with no server installed, the screen says "Engine not installed yet", never a fake "ready". In a normal browser the screen shows a gold "Preview (no engine)" tag.
- **Bugs the tests caught:**
  - **"Try again" stuck on "stopped":** the old "gave up" stayed in the history and kept deciding the state, so the button would have done nothing visible. Fixed with `run_from`.
  - **Arabic project letters:** Study, Life and AI all showed "ا" (the first letter of "ال…"). Each project now has its own initial.
  - **"Restarted 1 times":** wrong grammar. It now says once / twice / ٣ مرات / ١١ مرة.

**4. How it looks.** The real app window, with the stand-in server: `docs/img/step1_real_window.png`. Self-repair after I killed the server by hand: `docs/img/step1_real_self_repair.png`. Arabic, light and dark: `docs/img/step1_ar_dark_ready.png` and the other `step1_*` files.
```
 window opens ─▶ Rust: find llama-server ─found─▶ start quietly ─▶ /health ok ─▶ "Engine ready" (teal)
                                  └─missing─▶ "Engine not installed yet" (orange)
 server dies ─▶ "restarting" (gold, pulsing) ─▶ ready again     window closes ─▶ server stopped
```

**5. Practice.** In `app/desktop/src/i18n.ts`, find `"engine.ready"` in both lists. Change the English to "Engine ready ✓" but leave the Arabic alone. Ask Claude to run `npm test`. It still passes, because only the *keys* must match. Now delete the Arabic line completely and run it again: the "same keys" test fails. That is the guard that stops a screen from showing up half in English.

**6. Terms.**
- background thread / خيط في الخلفية
- command (Tauri) / أمر
- front end / الواجهة
- back end / الجزء الخلفي
- poll / يسأل كل شوية
- stop switch / مفتاح إيقاف
- job object (Windows) / مجموعة عمليات
- capability / permission / صلاحية
- plural rules / قواعد الجمع
- right-to-left (RTL) / من اليمين للشمال

## Lesson 5 — Loading and swapping models (تحميل الموديلات وتبديلها)

**1. What and why.** Think of the crane yard (ساحة الونش) with a fixed amount of space. Before a new crane comes in, the yard manager checks the space in exact metres. If it doesn't fit, he moves out the crane that was used longest ago, never the main crane that is booked all month (pinned / مثبّت). If even that isn't enough, he says "no" honestly instead of squeezing it in.
llama-server's **router mode (وضع الموزّع)** can load and unload models while it runs. Our app is the yard manager: it decides **what** to unload, and the router only does **how**. We switched the router's own unloading off, so there is exactly one decider.

**2. The key code** (`app/engine/src/router.rs`, shortened):
```rust
let plan = plan_load(budget, reserve, &loaded, &want)   // the tested planner decides
    .map_err(LoadError::WontFit)?;                      // honest "no": nothing is touched
for u in &plan {
    backend.unload(u)?;                                 // POST /models/unload
    wait_for(u, |s| s == Unloaded)?;                    // really gone before loading
}
backend.load(id)?;                                      // POST /models/load answers at once…
match wait_for(id, |s| s == Loaded || s == Failed)? {   // …so wait until it is really ready
    Loaded => Ok(report),                               // with the time it took
    _ => Err(LoadError::Broken(id)),                    // a broken file is said plainly
}
```

**3. Safety.**
- **Memory:** the app never loads more than fits in 96 GB minus 4 GB kept for Windows. 10,000 generated cases check this after every step. A model that is still loading counts as using memory.
- **The brain is protected:** a pinned model is never unloaded. The generator checks this in every case.
- **Honesty:** unknown size → error, not "0 MB". Broken file → "broken", not "ready".
- **Privacy:** all talk with the engine stays on `127.0.0.1`. Model files live in the app's own folder.
- **Tests that were wrong, fixed openly:** twice the *test* was unfair, not the app. Once it blamed the app for a model that finished loading by itself. Once it judged an unload by what happened later instead of what was known when the app decided. Both are explained in comments in `tests/generators.rs`.
- **A screen bug found:** "1 models loaded". Counting words now come from one shared place for both languages.

**4. How it looks.** `docs/img/step2_real_models.png`: the real app with the real engine shows "0.3 GB of 96 GB" and the loaded model.
```
want "big" ─▶ list models ─▶ plan: unload "small" (oldest, not pinned) ─▶ unload ─▶ wait
          ─▶ load "big" ─▶ "loading"… ─▶ "loaded" ✓ (713 ms here; target on the PX13 ≤ ~10 s)
pinned in the way ─▶ honest "no", nothing changed
```

**5. Practice.** In `app/engine/tests/router_real.rs`, the budget is 300 MB with models of 101 MB and 259 MB. Guess: if the budget were 400 MB, would loading the big model still unload the small one? (101 + 259 = 360.) Change `300` to `400` in the `Manager::new` line and ask Claude to run the real test. It will fail where it expects an unload. That shows the planner only unloads when it must.

**6. Terms.**
- router mode / وضع الموزّع
- load / unload / تحميل / تفريغ
- swap / تبديل
- asynchronous (answers now, finishes later) / غير متزامن
- checksum (SHA-256) / بصمة الملف
- model file (GGUF) / ملف الموديل
- worker thread / خيط شغل جانبي
- graphics memory / ذاكرة الجرافيكس

## Lesson 6 — Building for Windows on GitHub's computers (بناء نسخة ويندوز على أجهزة GitHub)

**1. What and why.** Think of sending a new crane part to a test yard before it goes to your site. Our container is Linux, but your laptop is Windows. **GitHub Actions** (أجهزة GitHub الأوتوماتيك) lends us a real Windows computer for every change. It runs every test there, puts the engine inside the app, and packs it all into one installer (برنامج التسطيب).

**2. The key code** (`.github/workflows/windows.yml`, shortened):
```yaml
runs-on: windows-latest                 # a real Windows computer
- run: Invoke-WebRequest $url ...       # download llama.cpp b12966
  # stop if the file's fingerprint (SHA-256) is not exactly the locked one
- run: cargo test --release             # engine tests on Windows, with the real engine
- run: npm test                         # screens in both languages
- run: Copy-Item ... src-tauri/engine/  # the Vulkan engine goes inside the app
- run: npx tauri build                  # → Super App_0.1.0_x64-setup.exe
- uses: actions/upload-artifact@v4      # so Ali can download it
```

**3. Safety.**
- **Supply chain (سلسلة التوريد):** every downloaded file is checked against a locked fingerprint. A changed file stops the build instead of reaching your laptop.
- **Windows found real differences:** programs start slower on Windows (antivirus scan), and some Linux commands don't exist. Four test tools were wrong for Windows and were fixed openly. The app itself needed no fix.
- **The memory guard works on Windows:** a test proves that ending the app also ends the engine.
- **Not signed yet:** Windows will warn. That's honest: signing needs a paid certificate, which is a later decision.

**4. How it looks.**
```
push ─▶ GitHub Windows PC: download (checked) ─▶ tests ✓ ─▶ engine inside ─▶ installer ─▶ Ali downloads
```

**5. Practice.** Open the run link in `docs/TEST_STEP3_PX13.md`, click the step "Engine tests", and find the line `swap small -> big`. Compare it with this container's number (713 ms). Why could Windows be slower here? (Hint: GitHub's machine is a small, shared computer.)

**6. Terms.**
- workflow / خطوات البناء الأوتوماتيك
- installer / برنامج التسطيب
- artifact (build output to download) / ناتج البناء
- code signing / توقيع البرنامج
- SmartScreen warning / تحذير ويندوز
- supply chain / سلسلة التوريد
- start with Windows (autostart) / يشتغل مع ويندوز

## Lesson 7 — The engine's black box, and a counter that got stuck (الصندوق الأسود للمحرك، والعدّاد اللي علّق)

**1. What and why.** A plane has a **black box** (الصندوق الأسود). When something goes wrong, you read it instead of guessing. On the PX13 the engine closed about 3 seconds after every start, but the app was throwing away everything the engine said. So we couldn't know why. Now the app saves the engine's words and its **exit code** (كود الخروج: the number a program leaves behind when it closes) to a **log file** (ملف السجل): `%APPDATA%\app.superapp.desktop\logs\engine.log`.

The test you ran by hand gave a key clue: started from a console window, the engine **works** (it took ~21 s to get ready). So the engine is fine, and the problem is in *how the app starts it*.

**2. The key code** (`app/engine/src/supervisor.rs`, shortened):
```rust
fn spawn(&mut self) -> bool {
    let mut cmd = Command::new(&self.cfg.program);
    cmd.args(&self.cfg.args).stdin(Stdio::null());
    match self.open_log().and_then(|f| f.try_clone().ok().map(|g| (f, g))) {
        // the engine's normal output and its errors both go into the log
        Some((out, err)) => cmd.stdout(Stdio::from(out)).stderr(Stdio::from(err)),
        None => cmd.stdout(Stdio::null()).stderr(Stdio::null()), // no log (tests)
    };
    ...
}
// when it closes:
self.note(&format!("exited, code {:?}", st.code())); // e.g. "exited, code Some(-1073741819)"
```
- `open_log` writes a header line for each start (`=== start ...`), so every attempt is easy to find.
- `LOG_MAX_BYTES` (2 MB): a bigger log is renamed to `engine.old.log` and a new one starts, so it can never fill the disk.

**3. The second bug: a counter that got stuck.** Think of a car's old 6-digit odometer: at 999,999 km it can't go higher, so it stays stuck. If you then subtract a trip, you get a wrong answer. The memory planner added model sizes with `saturating_add`, which also stops at the biggest possible number. With absurdly huge sizes (only the random tests make those), "stuck total − unloaded model" was too small. So it approved a plan that **did not fit**. Fix: count in `u128`, a number type so big that these sums can't reach its limit:
```rust
let mut used: u128 = loaded.iter().map(|m| m.size_mb as u128).sum(); // exact, never stuck
let fits = |used: u128| used + want.size_mb as u128 <= usable as u128;
```
The test's own answer-checker (oracle / المصحّح) had the same stuck-counter mistake. It was fixed openly, with a note in `tests/generators.rs`. Result: all **2,500,000** possible random sample cases pass (before: 99.2 %).

**4. Safety.**
- **Privacy:** the log stays on your laptop, in the app's own folder. Nothing is sent anywhere. It holds the engine's start-up messages, not your chats.
- **Disk:** capped at 2 MB plus one old copy.
- **Money/memory:** the planner can no longer approve loading a model that doesn't fit. That would have meant a crash or a frozen laptop.

**5. Practice.** Open the latest Windows build on GitHub, click the step **"Shipped engine starts like in the app"**, and find the line `---- healthy after:`. How many seconds did the engine need on GitHub's computer? Compare it with the ~21 s on your PX13.

**6. Terms.**
- log file / ملف السجل
- exit code / كود الخروج
- console window / نافذة الأوامر
- overflow (a number too big for its box) / تجاوز السعة
- saturating (stops at the limit) / بيقف عند الحد الأقصى
- oracle (the test's answer-checker) / المصحّح

## Lesson 8 — A calculator you can trust with money (آلة حاسبة تأمنها على الفلوس)

**1. What and why.** A good site engineer doesn't trust a load chart they half-remember: they look it up. The AI is the same. It's good with words but can slip with numbers. So when a price, a weight or a length matters, the AI hands the sum to a **tool** (أداة): plain code that is always exact.

We didn't write the maths from scratch. We searched first and picked **fend-core** (MIT licence, safe for business). It counts with exact fractions, so 0.1 + 0.2 is exactly 0.3, and it knows units (tonnes, feet, bar…). Then we tried it on hard cases and found **traps**, and our code guards against each one:
- `1,5 + 1` → fend says **16**. In Egypt "1,5" often means one and a half. **We refuse and ask.**
- `2400 + 14%` → fend says 2400.14. You probably meant 2,736. **We refuse and ask.**
- Its rounding can be wrong: it showed 32739.00000000009 as **32740**. **Our own code does the rounding.**

**2. The key code** (`app/tools/src/calc.rs`, shortened):
```rust
pub fn calculate(input: &str) -> CalcResult {
    let clean = prepare(input)?;       // Arabic digits → 0-9; check commas, %, brackets
    let out = fend(&clean, 500ms)?;    // exact maths, stopped after half a second
    if out.starts_with("approx. ") {   // the answer had to be rounded
        let frac = fend(&format!("({clean}) to fraction"))?; // e.g. "98218/3", exact
        out = round_fraction(frac, 15); // WE round it: 32739.3333333333
    }
    CalcResult { ok: true, value: out, exact, .. }
}
```
- `prepare` is the guard at the gate: it refuses doubtful input instead of guessing.
- `exact: false` tells the AI (and you) that the answer was rounded.

**3. Safety.**
- **Money:** ambiguous commas and percents are refused, never guessed. Rounded answers are marked.
- **Frozen laptop:** a 500 ms limit stops sums like 10^10^10. Input longer than 1,000 characters is refused.
- **Licences:** fend-core (MIT) and num-bigint (MIT/Apache) are safe for business. evalexpr was rejected (AGPL).
- **Testing honestly:** the right answers come from our own exact fractions, not from fend. One million random cases: 100 %. About 1 % were too big for our checker. They are counted as "skipped", never as "passed".

**4. How it looks.**
```
"٢٬٤٠٠ × 15% of 3"  ─▶ prepare ─▶ "2400 * (15/100) * 3" ─▶ fend (exact) ─▶ 1080 ✓ exact
"1,5 + 1"           ─▶ prepare ─▶ refused: "did you mean 1.5 or 15?"
"100/7"             ─▶ fend: approx ─▶ fraction 100/7 ─▶ we round ─▶ 14.2857142857143 (rounded)
```

**5. Practice.** In `app/tools/tests/calc_generators.rs`, find the list in `rounding_known_cases`. Work out by hand what `2/3` should be with 15 significant digits. Then check your answer against the list. (Hint: the 16th digit decides whether the last one goes up.)

**6. Terms.**
- tool / أداة
- exact fraction / كسر مضبوط
- rounding / تقريب
- significant digits / أرقام معنوية
- thousands separator / فاصل الآلاف
- percent / نسبة مئوية
- unit conversion / تحويل الوحدات
- licence / رخصة

## Lesson 9 — The start-up ladder (سلّم التشغيل)

**1. What and why.** When a crane won't start in the normal mode, the operator doesn't give up: they try the next safe procedure, one step at a time, and note which one worked. The app does the same with the engine. On your PX13 the engine closed ~3 s after every start inside the app, while it ran fine started by hand. Now, if it keeps closing **before it was ever ready**, the app climbs a ladder:
- rung 0: normal (graphics chip, fastest);
- rung 1: without the Windows job object (the "die with the app" box);
- rung 2: the CPU-only engine (slower, but it doesn't use the graphics chip at all).

Every rung starts in the engine's own folder, because llama.cpp also looks for its parts in the "current folder". Each switch is written to `engine.log`.

**2. The key code** (`app/engine/src/supervisor.rs`, shortened):
```rust
fn startup_failed(&mut self) {
    if self.ever_ready || self.rung >= self.cfg.fallbacks.len() { return; } // was ready once? not a start-up problem
    self.rung_fails += 1;
    if self.rung_fails >= SWITCH_AFTER {           // 2 failures on this rung
        self.rung += 1;                            // climb one rung
        self.rung_fails = 0;
        self.guard = CrashGuard::new(self.cfg.policy); // fresh crash count, so the ladder isn't cut short
        self.note(&format!("start-up ladder: trying rung {}", self.rung));
    }
}
```

**3. Safety.**
- **Speed:** rung 2 is much slower for big models. It's a way to keep the app working while the log shows the real cause; it's not the final answer.
- **Memory:** on rung 1 the engine isn't in the job object, so if the app is killed in Task Manager the engine can stay running. A normal close still stops it. This is why rung 1 is only tried after rung 0 fails twice.
- **No guessing:** a crash *after* the engine was ready is a different problem; the ladder doesn't move then (tested).

**4. How it looks.**
```
start ─▶ rung 0 ✗ ✗ ─▶ rung 1 ✗ ✗ ─▶ rung 2 ✓ Engine ready   (engine.log: "ready on rung 2")
```

**5. Practice.** In `app/engine/tests/supervisor.rs`, read `ladder_climbs_to_the_rung_that_works`. How many times does the engine close before it is ready, and why exactly that number?

**6. Terms.**
- fallback / خطة بديلة
- job object (Windows box that ties processes together) / صندوق المهام في ويندوز
- current folder / المجلد الحالي
- environment variable / متغير بيئة

## Lesson 10 — Dates the code counts, not the AI (التواريخ بيحسبها الكود مش الذكاء الاصطناعي)

**1. What and why.** A crane rental from Sunday to Thursday is 5 working days in Egypt, but a quick guess could say 4 or 7. Dates have traps: leap years, months of 28–31 days, the Friday–Saturday weekend, holidays, and "3/12/2026" meaning 3 December here but March 12 in America. So dates are a **tool** too: the AI asks, the code answers exactly. The calendar comes from **jiff** (MIT licence); our code adds the Egyptian rules.

**2. The key code** (`app/tools/src/dates.rs`, shortened):
```rust
let (y, m, d) = if parts[0].len() == 4 {
    (n[0], n[1], n[2])                   // 2026-12-03: year first
} else if parts[2].len() == 4 {
    (n[2], n[1], n[0])                   // 3/12/2026: Egyptian order, day first
} else if parts[2].len() <= 2 {
    return Err(TwoDigitYear);            // 3/12/26: 1926 or 2026? ask, don't guess
} ...
Date::new(y, m, d).map_err(|_| Impossible)  // 29/2/2026 is refused, never "fixed"
pub const EGYPT_WEEKEND: [Weekday; 2] = [Weekday::Friday, Weekday::Saturday];
```

**3. Safety.**
- **Money:** a wrong number of rental days is a wrong invoice. Every count is exact and tested against separate maths.
- **No silent fixes:** an impossible date is refused, because "fixing" 31/2 to 3/3 could hide a typo.
- **Testing the tests:** we broke the code on purpose 4 ways (a *mutation test* / اختبار التخريب); the tests caught every one.

**4. How it looks.**
```
"من ٦/١٢/٢٠٢٦ لحد ١٠/١٢/٢٠٢٦ كام يوم شغل؟" → AI → working_days_between(6 Dec, 10 Dec, Fri+Sat) → 5
"Thursday + 1 working day"                → add_working_days → Sunday 13 Dec (Fri, Sat skipped)
```

**5. Practice.** Using a calendar, count the Egyptian working days from 1 to 31 January 2027. Then find the line in `dates_known_cases` that checks a similar sum and add your own case.

**6. Terms.**
- working day / يوم شغل
- weekend / الإجازة الأسبوعية
- leap year / سنة كبيسة
- holiday / إجازة رسمية
- mutation test / اختبار التخريب
- ISO date format / صيغة التاريخ الدولية

## Lesson 11 — Reading Ali's Excel and CSV files exactly (قراءة ملفات الإكسل والـCSV بالظبط)

**1. What and why.** Imagine a clerk copying a price list by hand: if they skip one empty line, every price after it lands on the wrong crane. That is exactly what a popular CSV library did (it skipped blank lines). So the app reads spreadsheets with **code**, never by asking the AI to "look" at them: Excel files through **calamine** (MIT licence), CSV through our own small parser. When Ali asks "what's in B7?", the answer is the real cell, with the file and sheet it came from.

**2. The key code** (`app/tools/src/sheets.rs`, shortened):
```rust
for sep in ['\t', ';', ','] {                       // try each separator / فاصل
    let (rows, stray) = split_csv_checked(text, sep, 50); // first 50 lines only
    let score = (stray == 0,                           // 1st: no broken quotes
                 most_lines_with_same_column_count);   // 2nd: a tidy table
    if score > best.1 { best = (sep, score); }         // tie → earlier one wins
}
let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&bytes); // Excel's hidden mark
if row == "" { rows.push(vec![]) }                     // blank line kept: row 7 stays row 7
```

**3. Safety.**
- **Data:** a shifted row means a wrong price or the wrong crane. Every cell is checked against what was written (over 300,000 random files).
- **No guessing:** a wrong sheet name gets "this sheet doesn't exist; the sheets are: …"; an old Arabic-Windows CSV gets "save it as CSV UTF-8", never scrambled letters.
- **Size:** files over 200 MB or 5 million cells are refused, so the laptop can't freeze.
- **Privacy:** the file is only read on Ali's laptop; nothing is sent anywhere.

**4. How it looks.**
```
prices.csv:  Crane;Tons;Price          ← ";" picked (tidy, no broken quotes)
             LTM 1100;100;"12,500"      ← "12,500" stays one cell
             (blank line)               ← kept, so the next row is still row 4
             ونش ٥٠ طن;50;8000
"كام سعر الونش في الصف ٤؟" → AI → read_sheet("prices.csv").cell("C4") → 8000 (prices.csv, C4)
```

**5. Practice.** In Excel, make a sheet with an empty row in the middle and save it as "CSV UTF-8". Open it in Notepad: find the blank line and the quotes around any text that has a comma. Then add one line to `sheets_known_cases` that checks a cell after the blank line.

**6. Terms.**
- spreadsheet / جدول بيانات (شيت)
- cell / خلية
- separator (delimiter) / فاصل
- quote / علامة تنصيص
- encoding (UTF-8) / ترميز الحروف
- BOM (byte order mark) / علامة خفية أول الملف
- blank line / سطر فاضي

## Lesson 12 — Units that speak Egyptian (وحدات بتتكلم مصري)

**1. What and why.** If a customer says "50 ton crane", which ton? In Egypt a طن is 1,000 kg, but an American "ton" is 907 kg and a British one is 1,016 kg. That's up to 5 tonnes of difference on a 50-ton job, which is dangerous on a crane. So the app **asks instead of guessing** when the English word "ton" is alone. It also now understands Arabic units (فدان، قيراط، طن، متر مربع) the way people write them: "٥٠طن بالكيلوجرام", "٣ قيراط بالمتر المربع".

**2. The key code** (`app/tools/src/calc.rs`, shortened):
```rust
pub const CUSTOM_UNITS: &[(&str, &str, &str)] = &[
    ("feddan", "feddans", "4200 m^2"),   // one place: change here only
    ("qirat", "qirats", "175 m^2"),      // feddan / 24
    ("short_ton", "short_tons", "2000 lb"),
];
let key = arabic_key(word);              // أطنان = اطنان, ساعة = ساعه, no short vowels
if key == "كيلو" { return Err(fail("ambiguous_kilo", "kg / km")) } // ask, don't guess
match prev_word { Some("metric") => "tonne", Some("short") => "short_ton",
                  Some("long") => "long_ton", _ => return Err(ambiguous_ton) }
```

**3. Safety.**
- **Crane loads:** a wrong ton is a safety problem, not only a money problem, so a plain "ton" is refused with the three choices.
- **No invented data:** the feddan has 3 different values in the sources; we picked the common 4,200 m² and asked Ali. The ardeb (91.7 L to 198 L) is left out.
- **Tested:** 500,000 random questions, all correct. 4 deliberate bugs were all caught.

**4. How it looks.**
```
"٥٠ طن بالكيلوجرام"      → 50000 kg
"٣ قيراط بالمتر المربع"   → 525 m^2
"٤ فدادين الى قراريط"     → 96 qirats
"1 ton to kg"            → which ton? tonne (1000 kg) / short ton (907.18 kg) / long ton (1016.05 kg)
"٥ كيلو"                 → كيلوجرام ولا كيلومتر؟
```

**5. Practice.** Work out by hand how many m² are in 2 feddan + 5 qirat, then check it in `units_known_cases` by adding a line like `assert_eq!(v("2 feddan + 5 qirat to m^2"), "9275 m^2");`.

**6. Terms.**
- unit / وحدة قياس
- conversion / تحويل
- feddan / فدان
- qirat / قيراط
- metric ton (tonne) / طن متري
- ambiguous / ملتبس (له أكتر من معنى)

## Lesson 13 — Downloads that never leave a broken model (تحميل عمره ما يسيب موديل بايظ)

**1. What and why.** Think of a truck bringing a 60-ton crane in parts. If the road is closed halfway, you don't send the parts back and start again; you continue tomorrow from where it stopped. And before you use the crane, you check every part against the list. Model files are 20–70 GB, and home internet drops. So the app: (1) keeps the half file as `name.part`, (2) continues from the last byte, (3) checks the whole file with its **SHA-256** (a fingerprint / بصمة) before using it.

**2. The key code** (`app/engine/src/download.rs`, shortened):
```rust
let part = part_path(&job.dest);                 // "model.gguf.part": never the real name
let mut have = len_of(&part);                    // bytes we already have
let opened = fetch.open(&job.url, have)?;        // ask for "the rest, from byte `have`"
if opened.total != job.size { return Err(SizeMismatch) }  // another file? stop
if have > 0 && !opened.resumed { have = 0 }      // server sent all again: start over
/* ... write bytes, retry if the connection drops ... */
if sha256_file(&part)? != want {                  // fingerprint check
    fs::remove_file(&part); return Err(ChecksumMismatch) }
fs::rename(&part, &job.dest)?;                   // only now it gets its real name
```

**3. Safety.**
- **Data:** a broken model can give wrong answers or crash the engine; it can never be used, because only a checked file gets the real name.
- **Disk:** it refuses to start without room for the rest + 2 GB, so Windows never fills up.
- **Internet:** nothing downloads without your OK (size + licence shown first).
- **Tested:** 22,500 broken-internet cases plus a real web server; 4 deliberate bugs caught.

**4. How it looks.**
```
model.gguf.part  [██████████░░░░░░░░░░] 9.0 / 22.4 GB   ← internet drops
                  ↓ next try asks: "bytes from 9.0 GB"
model.gguf.part  [████████████████████] 22.4 GB → SHA-256 ✓ → renamed to model.gguf
```

**5. Practice.** In `tests/download.rs`, find `real_http_resumes_after_a_cut`. Change the cut from a third (`/ 3`) to a half (`/ 2`) and run `cargo test --release --test download real_http`. It should still pass. Why?

**6. Terms.**
- download / تحميل
- resume / يكمّل من مكان ما وقف
- checksum, SHA-256 / بصمة الملف
- partial file (.part) / ملف ناقص
- HTTP Range / طلب جزء من الملف
- rename / تغيير الاسم

## Lesson 14 — The app picks the model, you can still pick (التطبيق بيختار، وانت كمان تقدر)

**1. What and why.** Think of a site manager with a team of operators. For each lift, the manager picks the right operator. If the best one is off today, a good second one does it. If the boss names an operator, the boss's choice wins, and if that operator can't come, the manager says so instead of quietly sending someone else. Our chooser does exactly that with models, and the memory planner makes room (it sends home whoever was idle longest, never the "pinned" Brain).

**2. The key code** (`app/engine/src/choose.rs`, shortened):
```rust
if let Some(m) = manual {                         // Ali's own pick
    if let Some(size) = size_of(m) {
        return match plan_load(budget, reserve, loaded, &want(m, size)) {
            Ok(unload) => Ok(Decision { model: m, why: Manual, unload, .. }),
            Err(why) => Err(ManualDoesNotFit { model: m, why }), // say it, don't swap
        };
    }
}
for id in job_list.chain(brain_list) {            // best first, Brain as the fallback
    if let Some(size) = size_of(id) {             // downloaded?
        if let Ok(unload) = plan_load(..) { return Ok(..) } // fits (after unloading)?
    }
}
```

**3. Safety.**
- **Your choice is respected:** the app never silently replaces the model you picked.
- **Memory:** nothing loads unless code proved it fits in the 96 GB; the Brain is pinned so it is never unloaded.
- **No surprise downloads:** a missing model is only *suggested*; the download asks first.

**4. How it looks.**
```
Job: Egyptian Arabic → Jais downloaded? yes → fits? 72.8 + 22.4 = 95.2 ≤ 96 ✓ → Jais
Job: Coding          → Coder downloaded? no → Brain answers + "Download Coder (22 GB)?"
You pick Gemma       → needs room → unload Search (idle longest) → Gemma
```

**5. Practice.** In `tests/choose.rs`, `team_p_example`, change the budget from `96_000` to `94_000` in the first case. What does the app do now for Egyptian Arabic, and why? Run `cargo test --release --test choose team_p` to check your answer.

**6. Terms.**
- fallback / بديل احتياطي
- pinned / مثبّت (مش بيتشال)
- least recently used / اللي بقاله أطول وقت مش مستعمل
- preference order / ترتيب الأفضلية
- override / اختيارك بيغلب

## Lesson 15 — A model list you can trust (قايمة موديلات تقدر تثق فيها)

**1. What and why.** Before a crane leaves the yard, the dispatcher checks the job sheet: which crane, which serial number, which parts. Our model list is that sheet: each model's exact files, sizes and fingerprints, locked to one fixed version on Hugging Face (a **commit** / نسخة ثابتة), so nobody can swap a file under us. And a model only "arrives" in the engine's garage (`models/`) when every part is there and checked.

**2. The key code** (`app/engine/src/catalog.rs`, shortened):
```rust
pub fn url(&self, f: &FileEntry) -> String {        // pinned link: repo + fixed commit + file
    format!("https://huggingface.co/{}/resolve/{}/{}", self.repo, self.commit, f.path)
}
if !hex(&sha256, 64) { return Err(..) }              // a fingerprint must look like one
if main.len() > 1 || main.iter().any(|n| is_part(n)) { /* all parts 1..n present */ }
pub fn move_in(..) {                                 // downloads/<id> → models/<id>
    if !is_installed(model, downloads_dir) { return Err(..) } // every file, exact size
    /* refuse stray files like "x.gguf.part" */
    std::fs::rename(&from, &to)                      // one step: never half a model
}
```

**3. Safety.**
- **Data:** a wrong or half model is never loaded; the list itself is checked by rules, and online against Hugging Face (9 of 9 files match).
- **Licences:** each model shows its licence in both languages; the stricter licence wins when two disagree.
- **No surprise:** the list only describes models; downloading still asks first.

**4. How it looks.**
```
downloads/brain/  part1 ✓  part2 ✓  mmproj ✓   → all checked → move → models/brain/
downloads/jais/   jais.gguf.part (9.0 / 22.4 GB) → stays in downloads, engine can't see it
```

**5. Practice.** Open `app/engine/catalog/team_p.json` and add up the brain's three file sizes. Is it 67.3 GB? (1 GB = 1,000,000,000 bytes here.) Then find the test that checks the same sum.

**6. Terms.**
- catalog / قايمة (كتالوج)
- commit / نسخة ثابتة من الملفات
- shard (part) / جزء من الملف
- vision projector (mmproj) / ملف الرؤية (الصور)
- folder rename / نقل الفولدر مرة واحدة

## Lesson 16 — The Models screen: the app decides, the screen explains (الشاشة بتشرح، التطبيق بيقرّر)

**1. What we built and why.** Think of a football coach and the scoreboard. The coach (Rust code / كود Rust) picks who plays, and the scoreboard (the screen / الشاشة) only shows the score and the line-up in plain words. The scoreboard never picks a player. The Models screen works the same way. The Rust **desk** (`src-tauri/src/models.rs`) joins the model list, the downloader and the chooser, and writes every choice into a log. The React screen (`src/ModelsScreen.tsx`) only draws what it is told. Every sentence comes from one file, `src/modelsText.ts`, so a test can check every word and number without opening a window.

**2. The key code** (`src/i18n.ts`, the shared translator; the bug the generator found):
```ts
const isNumber = (v: string | number) =>            // is this value a plain number like 12 or 62.7?
  typeof v === "number" || /^-?\d+(\.\d+)?$/.test(v);
// in t(): only numbers get Arabic digits; names like "Qwen3.8" stay exactly as written
(name in vars ? (isNumber(vars[name]) ? localDigits(lang, String(vars[name])) : String(vars[name])) : m)
// in localDigits(): a dot becomes "٫" only BETWEEN two digits, so "١٢٫٥" yes, but a full stop stays "."
.replace(/(?<=[٠-٩])\.(?=[٠-٩])/g, "٫")
```
Before this fix, an Arabic screen showed "Qwen٣٫٨" instead of "Qwen3.8", and some sentences ended with "٫". The fix went into the **one shared place** (`t()`), so every screen is fixed at once. A test now guards it.

**3. Safety.**
- **Downloads ask first.** The Download button only opens a box that shows the size and the licence. The download starts only after Ali presses Download in that box (موافقة الأول / ask first).
- **Free space is checked before the first byte** (Windows' own number + 2 GB spare). If there isn't enough, nothing is written.
- **A damaged file is never used.** The SHA-256 is checked before the model moves into the models folder. After a model moves in, the engine restarts to see it, and the log says so.
- **Pause keeps the `.part` file**, so Continue resumes and doesn't start from zero.
- **Ali's own pick is never swapped silently.** If it doesn't fit, the screen says so.
- **Privacy:** nothing is sent anywhere except the file requests to Hugging Face, and only after Ali says yes.

**4. How it looks:** `docs/img/models_en_light.png`, `models_ar_dark.png` (also `en_dark`, `ar_light`). From top to bottom:
```
[Models ............................. (●) Automatic]
[Use a model yourself ........ (Automatic ▾)]
[██████ Brain 62.7 GB ██|Search|........ free]   66.7 of 96 GB
[Right now in memory … / Next, for each job …]
[Ask first: For Coding … 20.5 GB. Download? [Download] [Not now]]
[Your team: one card per model + status + Pause/Continue]
[What the app decided: 00:04 Started downloading Jais …]
[▸ Advanced (manual load and unload)]
```

**5. Practice for Ali.** In `src/i18n.ts`, find `"st.installed"`. Change the Arabic text to your own wording. Run `npm test` in `app/desktop` (Claude can run it for you) and see that the tests still pass. Then try deleting the Arabic line completely and run the tests again: one test fails and names the missing key. That test is the guard that stops a half-translated screen from ever shipping.

**6. New terms.**
| English | Egyptian Arabic | Meaning |
|---|---|---|
| desk (back-end) | المكتب / الجزء اللي ورا | Rust code that decides and remembers |
| command (Tauri) | أمر | a function the screen can call in Rust |
| poll | يسأل كل شوية | ask for fresh data every second |
| placeholder | خانة فاضية | `{model}` in a sentence, filled in later |
| decision log | سجل القرارات | the list of what the app chose, and when |
| helper model | موديل مساعد | a small model that helps another (reranker) |

## Lesson 17 — From your message to the first word (من رسالتك لأول كلمة)

**1. What we built and why.** Think of a restaurant. The **waiter** (job finder / بيحدد نوع الطلب) hears your order and knows if it's grills or desserts. The **manager** (chooser / اللي بيختار) picks the cook who is free and good at it, and if the kitchen is full, sends one cook home first (unload / يفضّي مكان). The **cook** (the model / الموديل) cooks, and the **runner** (stream reader / قارئ البث) brings each plate the moment it's ready instead of waiting for the whole meal. Last, the **notebook** (decision log / سجل القرارات) records who cooked what, and how fast.
In the app: `jobs.rs` (waiter), `choose.rs` + Models desk (manager), `host.load` (kitchen space), `stream.rs` (runner), `chat.rs` joins them, `ChatScreen.tsx` shows it.

**2. The key code** (`src-tauri/src/chat.rs`, one turn):
```rust
let d = detect(text, has_image);                  // 1. which job? (code, < 1 ms)
let plan = view.plans.into_iter().find(|p| p.job == job);   // 2. which model? (Ali's pick wins)
let l = host.load(&model);                        // 3. load; unload others only if the memory plan says so
let r = stream::chat(port, &model, &msgs, max_tokens, &cancel, &mut |p| match p {
    Piece::Text(t) => emit(ChatEvent::Token { text: t.clone() }), // 4. each word to the screen at once
    _ => {}
});
desk.log("answered", &model, detail);             // 5. written down
```

**3. Safety.**
- The engine listens on 127.0.0.1 only, so nothing leaves the laptop.
- Your words are stored exactly as you typed them.
- Stop works at once and keeps what was already written.
- If nothing is downloaded or nothing fits, it says so and offers "Open Models". It never silently uses something else.
- Only one message is answered at a time ("busy"), so two answers can't get mixed.
- The history is trimmed (the newest messages are kept), so a long chat can't overflow the model.

**4. How it looks:** `docs/img/chat_en_light.png` and `chat_ar_dark.png`. Under each answer: *job · model · first word in 0.2 s · loaded in 0.4 s*.

**5. Practice for Ali.** In `app/engine/src/jobs.rs`, find the `EGY` list. Add a word you use a lot (for example "طب"). Ask Claude to run `cargo test --test jobs` and see whether the pass rate stays at 100 %.

**6. New terms.**
| English | Egyptian Arabic | Meaning |
|---|---|---|
| job / task type | نوع المهمة | what kind of help a message needs |
| stream | بث / حتة حتة | the answer sent word by word |
| first-token time | وقت أول كلمة | question sent → first word shown |
| swap | تبديل | unload one model, load another |
| event | حدث | a small message from Rust to the screen |
| history | سجل المحادثة | earlier messages sent with the new one |

## Lesson 18 — Exact sums answered by code, not guessed (الحسابات بالظبط بالكود، مش تخمين)

**1. What we built and why.** If you ask a person "15,000 × 1.14?", a careful person grabs a calculator (آلة حاسبة) instead of guessing. Now the app does the same thing. When a message is **only** a calculation or a unit conversion, the calculator answers it exactly in a few milliseconds, with no model needed (it even works before any model is downloaded). The answer is labelled "computed exactly by code". If the sum can be read two ways ("5 tons": metric, short or long?), it **asks** instead of guessing.

**2. The key code** (`app/tools/src/quick.rs`):
```rust
let c = core(text);                      // take off polite words: "احسب", "how much is", "؟"
if !looks_like_maths(&c) { return None; } // needs a number AND an operation, and few words
let r = calculate(&c);                   // the exact calculator (fend), the same one as before
if r.ok { return Some(Quick::Answer { expr: c, value: r.value, exact: r.exact }); }
// ton / kilo / comma / percent that can be read two ways → ask; anything else → the model reads it
```
The guard `looks_like_date_or_phone` stops "2026-12-03" from being "calculated" as 2011. A mutation test proved it: with the guard removed, the test fails.

**3. Safety.**
- Normal sentences full of numbers ("I need a 50 ton crane for 3 days") are never caught; a test checks 21 of them.
- The value is never changed. Arabic screens only show it with Arabic digits.
- Both the question and the answer are kept in the chat history, so the model knows them later.

**4. How it looks:** in the Chat, the answer appears in big digits, with "Calculator · computed exactly by code" under it.

**5. Practice for Ali.** In the Chat, type `احسب 3 فدان الى متر مربع` and check that the answer is 12600 m². Then type `5 tons to kg` and see it ask which ton you mean.

**6. New terms.**
| English | Egyptian Arabic | Meaning |
|---|---|---|
| tool | أداة | exact code the app uses instead of guessing |
| instant answer | رد فوري | answered by code with no model |
| ambiguous | ليه أكتر من معنى | can be read in two ways |
| guard | حماية / شرط | a check that blocks a known wrong case |

## Lesson 19 — Dates answered by a calendar, not guessed (التواريخ بالتقويم، مش تخمين)

**1. What we built and why.** Ask a busy office worker "how many working days between 6/12 and 10/12?" and a careful one opens the calendar (التقويم) and counts; a hurried one guesses. AI models are the hurried kind: they often miss leap years or forget that Egypt's weekend is Friday + Saturday. So now, when a message is a date question, the app's own calendar code answers it exactly, in the language you wrote in, before any model is asked. It works with no model downloaded.

It understands: days between two dates, working days between two dates (Friday + Saturday off, both days counted), adding or going back N days / weeks / months / years / working days, and "what day is …". Dates can be written `2026-12-03`, `3/12/2026`, `03-12-2026`, `3.12.2026` or `٣/١٢/٢٠٢٦`.

**2. The key code** (`app/tools/src/quick.rs`, `quick_date`):
```rust
let dates = date_tokens(text);                 // every "a/b/c"-shaped word, read by parse_date
let span_q = has_any(&low, &["between", "كام", "بين", …]);   // WHOLE words only
let sum_q  = (days || months) && has_any(&low, &["add", "after", "ضيف", "بعد", …]);
let asked = match dates.len() { 2 => span_q, 1 => sum_q || weekday_q, _ => false };
if !asked { return None; }                      // only mentions a date → the model reads it
// "3/12/26" → asks for the full year; "31/2/2026" → says it is not a real day
let (n, unit) = count_in(text, &dates)?;        // the number AND the word right after it: "30 days"
```
- `has_any` matches whole words. Without that, "قبل" (before) was found inside "المقبل" (next). A mutation test proved the rule is needed: with it removed, 3 tests fail.
- `count_in` reads the unit **right after** the number, so "what day is it 2 months after …" adds 2 months, not 2 days.

**3. Safety.**
- A sentence that only mentions a date ("the meeting is on 3/12/2026", "version 1.2.3", a phone number) is never caught; 16 such sentences are checked on every run.
- A 2-digit year or an impossible day is **asked about**, never guessed.
- The answer always shows the weekday, so you can check it at a glance, and says that the weekend is Friday + Saturday and that official holidays are not included yet.

**4. How it looks:**
```
 You:  كام يوم شغل بين ٦/١٢/٢٠٢٦ و ١٠/١٢/٢٠٢٦؟
 App:  ٥ يوم شغل من ٢٠٢٦-١٢-٠٦ لـ ٢٠٢٦-١٢-١٠، اليومين محسوبين (الإجازة جمعة وسبت…)
       التقويم · محسوب بالظبط بالكود (الإجازة جمعة وسبت) · أول كلمة في ٠٫٠ ث
```

**5. Practice for Ali.** In the Chat, type `ضيف 30 يوم على 3/12/2026` and check that the answer is 2027-01-02 (Saturday). Then type `كام يوم بين 3/12/26 و 1/1/27` and see it ask for the full year.

**6. New terms.**
| English | Egyptian Arabic | Meaning |
|---|---|---|
| calendar | التقويم | the code that knows every month's days and every weekday |
| working day | يوم شغل | a day that is not Friday or Saturday (or a holiday) |
| whole-word match | مطابقة الكلمة كاملة | "قبل" counts only as its own word, not inside "المقبل" |
| unit | وحدة | days, weeks, months, years |

## Lesson 20 — Saved chats: every conversation kept on your laptop (الشاتات المحفوظة)

**1. What we built and why.** Think of a notebook where each conversation gets its own page, and the newest page is always on top. Before, closing the app was like tearing the page out. Now every chat is saved as one small file (ملف) in the app's own folder on your laptop, the moment each answer finishes. The side panel on the Chat page shows them, as in the prototype you approved: "+ New chat", "Search chats" (Ctrl K), then your recent chats. Click one and it comes back exactly as it was, and the model remembers it again.

**2. The key code** (`src-tauri/src/chats.rs`):
```rust
let tmp = dir.join(format!("{id}.json.tmp"));   // 1. write a temporary copy first
std::fs::write(&tmp, body)?;
std::fs::rename(&tmp, &path)?;                  // 2. then swap it in, in one step
// ids are made by code: only a–z, 0–9 and "-"
pub fn valid_id(id: &str) -> bool { … b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' }
// search: every word of the query, after cleaning both sides (أ/ا, ة/ه, ى/ي, marks, ٣ → 3)
words.iter().all(|w| hay.contains(w.as_str()))
// delete = move to chats/trash/ (a backup), never erase
```
- Write-then-swap means a power cut mid-save can never leave a half-written chat.
- The id rule blocks file-path tricks like `..\` (going up a folder).

**3. Safety.**
- **Privacy:** chats never leave the laptop. There is no upload anywhere in this code.
- **Your words exactly:** 22,500 random chats (Arabic, Franco, emoji, invisible marks, line breaks, `C:\Users\…`) are saved and read back character for character.
- **Never lost:** "×" first asks "Move … to the trash?", and the file is moved to a trash folder, not erased. A broken file is skipped in the list and left untouched.
- Only finished answers are saved: the same ones the model remembers.

**4. How it looks:** `docs/img/chats_ar_dark.png`, `docs/img/chats_en_light.png`, and the trash question in `docs/img/chats_trash_en_light.png`.

**5. Practice for Ali.** Ask two questions, press "+ New chat", and ask a third. Then type `الونش` in Search chats, then `الونش` with a different spelling like `ألونش`. Both should find the first chat.

**6. New terms.**
| English | Egyptian Arabic | Meaning |
|---|---|---|
| file | ملف | one saved thing on the disk |
| atomic save | حفظ مرة واحدة | write a copy, then swap it in, so it's never half-saved |
| trash / backup | سلة / نسخة احتياطي | kept aside, can be brought back |
| search | بحث / دوّر | find chats that hold every word you typed |

## Lesson 21 — Telling the model today's date (تاريخ النهارده للموديل)

**1. What we built and why.** A model is like a very smart person who has been asleep since the day its training ended: it doesn't know what day it is. Your laptop's clock does. So with every message, the app now adds one line to the model's instructions: "Today is 2026-12-04 (Friday), from Ali's laptop clock". It also tells the model to say so when something may have changed since its training (prices, news), instead of guessing.

**2. The key code** (`app/desktop/src/chat.ts` and `src-tauri/src/chat.rs`):
```ts
export function today(d = new Date()) {            // the laptop's own local date
  const p = (n: number) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())}`;
}
```
```rust
match today.map(parse_date) {                       // checked by the same date reader as the calendar
    Some(Ok(d)) => format!("{SYSTEM} Today is {d} ({weekday}), from Ali's laptop clock. …"),
    _ => SYSTEM.to_string(),                        // can't read it → leave it out, never guess
}
```

**3. Safety.** No internet is used; the date comes from the laptop. A broken date (like 31/2/2026) is left out instead of being passed on wrong.

**4. How it looks:**
```
 You  ──"كام يوم لحد رمضان؟"──▶ App adds: "Today is 2026-12-04 (Friday)" ──▶ Model
```

**5. Practice for Ali.** Ask the chat "النهارده إيه؟" once a model is downloaded. It should say Friday 4 December 2026, the same as your laptop's clock.

**6. New terms.**
| English | Egyptian Arabic | Meaning |
|---|---|---|
| system prompt | تعليمات النظام | the instructions the model reads before your message |
| local time | الوقت المحلي | the time where your laptop is, not in another country |
| training date | تاريخ التدريب | the last day the model learned anything new |

## Lesson 22 — "Does this need the internet?" and "What here is private?" (محتاج إنترنت؟ وإيه الخاص؟)

**1. What we built and why.** Imagine a careful office assistant. Before calling anyone outside, he asks himself two things: "Do I really need to call out, or do we already know this here?", and "Am I about to read out a client's phone number or a price?". The app now asks the same two questions, in code, before anything could be sent. This is the base of your web-search pick (W1 + W2 + W3); nothing is sent yet, because the search part waits for your OK.

**2. The key code** (`app/engine/src/web.rs`):
```rust
needs_web("سعر الدولار النهارده كام")          // → Some(Rate): changes every day
needs_web("احسبلي الإيجار ب ٢٠٠٠ في اليوم")   // → None: "في اليوم" = per day, not "today"
private_parts("كلمني على 010 1234 5678 بخصوص 1,250,000 جنيه", &names)
// → Phone "010 1234 5678", Money "1,250,000 جنيه"
without_private(text, &parts)                  // → "كلمني على بخصوص": the search without them
```
- Numbers are read group by group, and only sensible neighbours are joined, so "٣ ايام 2026 01012345678" is three numbers, not one long one.
- A currency goes with its own number ("4674859 EGP ٣ ايام": ٣ is days), and a plain 2026 is a year, not money.

**3. Safety.**
- No network at all here: it only reads the text.
- If two private finds overlap, they are **merged**, so "search without them" never leaves half a number behind.
- Names come only from your own data (the app passes them in); the code never invents a name.
- Bugs the 10,000-case generator found and I fixed: "في اليوم" sent to the web; neighbouring numbers glued into one; a link with hidden direction marks not seen; a year taken as money.

**4. How it looks:** screens A, B and C on https://claude.ai/artifact/TcUiNiqmx2jwfGLLxn2VST: the "needs the internet" card, the "searching…" line, and the 🔒 "this has a client's name and an amount" card.

**5. Practice for Ali.** For each of these, guess "internet or laptop?", then check against the rules: "سعر الحديد النهارده", "اشرحلي جدول الأحمال", "الأهلي عمل ايه امبارح", "احسب 2500 × 12".

**6. New terms.**
| English | Egyptian Arabic | Meaning |
|---|---|---|
| private data | بيانات خاصة | phone numbers, amounts, emails, IDs, client names |
| detector | كاشف | code that checks text for one kind of thing |
| redact | يشيل الخاص | take the private parts out before sending |
| honest rate | النسبة الحقيقية | the score on new sentences the code never saw |

## Lesson 23 — Web search: ask first, search, and say where every fact came from (البحث على النت)

**1. What we built and why.** Think of an office assistant at your crane company who isn't allowed to call outside without asking you. When a question needs today's news or prices, he comes to you and says: "I need to call out for this, and here is the exact sentence I'll say." If you say "you can call by yourself", he does, but he still tells you what he said. And if the sentence has a client's name or a price in it, he **always** asks first, and offers to say it without them. When he answers, he tells you which places he called. That is what the app now does with the internet. Only the search words leave the laptop (your pick P1), using **your own** Brave key.

**2. The key code** (`app/desktop/src-tauri/src/web_turn.rs`):
```rust
pub fn decide(text: &str, choice: Option<&WebChoice>, s: &WebSettings, names: &[String]) -> Step {
    match choice {                                           // 1. you already answered the card?
        Some(WebChoice::NoWeb) => return Step::Local,        //    "Answer without internet"
        Some(WebChoice::Search { query }) => ...,            //    search exactly the words you saw
        None => {}
    }
    let Some(r) = needs_web(text) else { return Step::Local };   // 2. no internet needed
    let parts = private_parts(text, names);                       // 3. anything private?
    if !has_key || !s.auto || !parts.is_empty() {                 // 4. Off, no key, or private → ask
        return Step::Ask { .. };
    }
    Step::Search { query, reason }                                // 5. On + nothing private → search
}
```
- The search runs only **after** the engine is ready, so a search is never wasted.
- The 3 top pages are read **side by side** (`std::thread::scope`), each with its own 8-second limit.
- The sources go into the **one** system message (some models refuse a second one).

**3. Safety.**
- **Your data:** nothing leaves unless the card is answered, or the switch is On and nothing private was found. Only the words go out, never chats, files or your name.
- **The key:** saved in the app's folder on this laptop. It never comes back to the screen (only `••••WXYZ`), is never written to the log, and is never in git. Paying for it and creating it are yours to do.
- **"May be old":** with no internet the tiny test model **made up** "$1.43" and didn't warn. So the warning line is shown by **code** whenever a search fails, never left to the model.
- **Bugs the generators found and I fixed:**
  - code inside a script with `a<b` hid the rest of the page;
  - an email (`ali.client@example.com`) was read as a website link;
  - a phone typed with two spaces (`+20  100  123  4567`) **wasn't seen as private, and would have been sent**;
  - source numbers showed `[1]` instead of `[١]` in Arabic.
- **Still open:** client names are caught only from a names list from your data, and that list is empty today. Amounts, phones, emails and IDs are always caught.

**4. How it looks:**
- Card A: `docs/img/web_a_en_light.png`
- Searching, then sources: `docs/img/web_b_ar_dark.png`
- Private card C: `docs/img/web_c_ar_light.png`
- Settings → Internet: `docs/img/settings_internet_en_dark.png`
```
Ali types ─► calculator/calendar? ─► needs internet? ─no─► model answers
                                       │yes
                         Off / no key / private? ─yes─► card: Search / Answer without internet
                                       │no (On)
                 engine ready ─► 🌐 Searching… [Stop] ─► Brave (words only) ─► read 3 pages
                                       ─► model answers, citing [1] [2] ─► sources + "opened 10:42"
```

**5. Practice for Ali.** For each, say which card you'd get with the switch **Off**, then **On**:
- "سعر الدولار النهارده"
- "عرض حسن علام بـ ١٬٢٥٠٬٠٠٠ جنيه، سعره كويس النهارده؟"
- "اشرحلي الهيدروليك"
- "weather in Cairo tomorrow" (with no key saved)

**6. New terms.**
| English | Egyptian Arabic | Meaning |
|---|---|---|
| API key | مفتاح الخدمة | a secret code that proves the search is yours (and is billed to you) |
| source / citation | مصدر | the page a fact came from, numbered [1], [2] |
| setting / toggle | إعداد / مفتاح تشغيل | an On/Off switch that's remembered |
| fake (test double) | نسخة تجريبية | a pretend internet used in tests, so tests never go online |
| in parallel | في نفس الوقت | several pages read at once instead of one after another |

## Lesson 24 — Smart free search: the model plans, code checks the numbers (بحث مجاني ذكي)

**1. What we built and why.** Imagine a new assistant at the crane yard. Before he phones anyone, he repeats your question back: "Understood: you want today's dollar price in pounds." Then he picks who to call: the bank for rates, the weather office for wind, or a general search for everything else. He reads a few answers. If they're not enough, he calls again with better words, at most 3 times (5 for a "deep" job). Then a strict accountant checks **every number** he wrote against the papers he brought back. Any number that isn't on a paper gets a ⚠ "couldn't confirm". That is the new search (your picks S1–S8): free and with no key. The **model** understands and plans, and the **code** checks the exact things.

**2. The key code** (`app/engine/src/research.rs`):
```rust
pub fn check_numbers(answer: &str, sources: &[(usize, String)], own: &[&str]) -> Vec<NumCheck> {
    let src_nums = sources.iter().map(|(n, t)| (*n, numbers(t)...));     // every number in every page
    for n in numbers(answer) {                                            // every number in the answer
        let found: Vec<usize> = src_nums.iter()
            .filter(|(_, ns)| ns.contains(&n.plain)).map(|(k, _)| *k).collect(); // which pages have it
        if found.is_empty() && own_nums.contains(&n.plain) { continue; }  // you typed it yourself → fine
        out.push(NumCheck { shown: n.shown, sources: found });            // empty → ⚠ couldn't confirm
    }
}
```
- `plain()` turns `٤٨٫٥٠`, `48.50` and `48,50` into the same thing, so Arabic digits match English ones.
- `parse_plan` never lets the model overrule code's "needs internet", and drops any name the model "found" that isn't really in your text.
- `safe_queries` re-checks the model's search lines. If the model rewrote your client's phone number into a search line, code catches it by its digits and asks you first.

**3. Safety.**
- **Privacy:** only search words go out. Phones, amounts, emails, IDs and client names always ask first, even if the switch is On. A test mutation (removing `safe_queries`) made the 10,000-case test fail with a phone sent, so the guard is proven to matter.
- **No key, no bill:** DuckDuckGo, Wikipedia, Open-Meteo (weather) and open.er-api (rates) are free. The Brave code is archived in `archive/brave_search/`, not deleted.
- **Made-up numbers:** the model can still invent a number. The check line shows it with ⚠, so you're never fooled silently.
- **Blocked:** if DuckDuckGo shows a robot page, the app says so and tries Wikipedia. It never pretends.
- **Honest limit:** this cloud server can't reach those sites, so the readers were built from the sites' known page shapes and tested with 10,000 fake pages each. The first **real** check is on your PX13.

**4. How it looks:** `docs/img/web_steps_en_light.png` (live steps + Stop), `docs/img/web_b_ar_dark.png` (answer + sources + ✓/⚠ lines), `docs/img/settings_internet_en_dark.png` (switch only, no key).
```
question ─► model: "Understood: …" + plan (JSON) ─► code checks plan (names real? private?)
   ─► known source (weather / rates / Wikipedia) ─► DuckDuckGo lines in parallel ─► read 4 pages (deep: 8)
   ─► enough? (model) ─no─► new lines (max 3 rounds, deep 5) ─► best paragraphs ─► answer [1][2]
   ─► code: every number ✓ found in [n] / ⚠ couldn't confirm
```

**5. Practice for Ali.** The answer says "the 100-ton crane costs 48.50 [1] and lifts 12.27 [2]". Source [1] says "48,50" and source [2] says "12.72". Which number gets ✓ and which gets ⚠? (Answer: 48.50 gets ✓, because the comma and the dot mean the same. 12.27 gets ⚠, because the digits are swapped.)

**6. New terms.**
| English | Egyptian Arabic | Meaning |
|---|---|---|
| plan (JSON) | خطة | the model's short written plan: what it understood, where to look, which search lines |
| round | جولة | one go of search → read → "enough?" |
| parser | قارئ الصفحة | code that pulls titles, links and text out of a page |
| fallback | خطة بديلة | what to try when the first way fails (DuckDuckGo → Wikipedia) |
| mutation test | اختبار التخريب | break the code on purpose to prove a test notices |
| rate limit | حد الطلبات | a site saying "too many questions, slow down" |

## Lesson 25 — Two search sites, saved answers, how deep to dig, and finding by meaning (R7: بحث أعمق وأذكى)

**1. What we built and why.** Back to the yard assistant from Lesson 24. Now he does four new things (your pick R7):
- **R1 — two phone books, not one.** He asks two search sites at once (DuckDuckGo and Yahoo). A page that both name moves up the list, like a mechanic two drivers recommend. If one site refuses, he tries a third (Mojeek), then Wikipedia.
- **R6 — a notebook.** Every answer he gets is written down on the laptop with the time. Ask the same thing again and he reads the notebook in 0.2 s, without the internet. Rates and weather are trusted for 1 hour, search lists for 1 day, pages for 7 days. "Search again now" ignores the notebook.
- **R2 — how hard to dig.** ⚡ Speed (1 round, 3 pages), ⚖ Balanced (up to 3 rounds, stops only when 4 pages from 4 different sites agree), 🔬 Deep (up to 5 rounds, 8 pages each). The model picks, and your tap wins.
- **R3 — finding by meaning, not just by words.** You ask in Arabic, "سعر ونش ليبهير مستعمل", but the page that answers is in English. Matching words finds nothing in common. A small **meaning model** (127 MB, MIT) turns every paragraph into a "fingerprint" of 384 numbers. Paragraphs that mean the same thing get fingerprints that point the same way, whatever the language. It works like a librarian who understands both languages, instead of one who only matches letters.

**We measured before switching it on** (10,000 made-up cases from your world: cranes, oil, Grandland, dollar, Turkish, VAT, Power Automate, tea; plus 2,500 new ones checked only at the end). How often the right paragraph was in the top 3:

| | words only | by meaning (the app now) |
|---|---|---|
| all questions | 80.3 % | **97.2 %** |
| Arabic question, English page (or the reverse) | 62.0 % | **94.8 %** |
| same language | 99.7 % | 99.8 % |

These numbers are from the held-out set. The rule was written **before** the numbers: switch it on only if it wins. Mixing words and meaning half-and-half was worse (93.9 %), so meaning decides and words only break near-ties.

**2. The key code** (`app/engine/src/meaning.rs`, `research.rs`):
```rust
pub fn blend(word: &[f64], meaning: &[f32]) -> Vec<f64> {
    let top = word.iter().cloned().fold(0.0f64, f64::max).max(1e-9);   // best word score
    word.iter().zip(meaning)
        .map(|(w, m)| *m as f64 + WORD_WEIGHT * (w.max(0.0) / top))      // meaning + 2 % words
        .collect()
}
// in research(): any failure of the meaning model → words, never no answer
let chunks = match meaning {
    Some(f) => match best_chunks_by_meaning(&pages, &terms, &job.text, budget, f) {
        Ok(c) => c,
        Err(_) => best_chunks(&pages, &terms, budget),                     // fall back to words
    },
    None => best_chunks(&pages, &terms, budget),                           // not downloaded
};
```
- `cosine` = how much two fingerprints point the same way (1 = same meaning).
- At most 64 paragraphs go to the meaning model per search (about 1.6 s on the test machine), and every page keeps at least one paragraph in the running.
- `meaning_fits` loads the meaning model only if it fits in memory **without pushing the chat model out**.

**3. Safety.**
- **Privacy:** the meaning model runs inside the same engine on your laptop (127.0.0.1). Your question and the pages never leave for this step.
- **Download asks first:** it's a 127 MB file from a pinned commit, with its exact size and SHA-256 checked (the same safe downloader as Lesson 13). Until you download it, everything works by words, as before.
- **Memory:** it never unloads your chat model. If there's no room, words are used. A real test proves this with the real engine.
- **Saved searches:** only good answers are saved (no robot pages). The folder has a 200 MB limit, and "Move to trash" keeps a backup.
- **Honest limits:** the test paragraphs are short and made up for testing (their numbers aren't facts). Real pages are longer, so the true gain must be checked on your PX13. Speed there isn't measured yet.

**4. How it looks.** Built after your OK: `docs/img/r7_searching_en_light.png` ("Searching · Balanced (auto) · round 1 of 3", what each site did, the merge), `docs/img/r7_chat_ar_dark.png` (depth row, "saved on this laptop", the same question again with "saved 10:42 · … ago" + "Search again now"), `docs/img/r7_settings_en_light.png` (saved searches + Move to trash, meaning model + Download, each asking first).
```
question ─► DuckDuckGo + Yahoo (same time) ─► merge (both named it → higher) ─► [refused → Mojeek → Wikipedia]
   ─► notebook? fresh copy → use it (0.2 s) │ else internet, then save
   ─► read pages (⚡3 / ⚖4 / 🔬8) ─► enough? (⚖: 4 sites) ─► best paragraphs:
         meaning model ready & fits? ── yes ─► meaning (+2 % words) ── fails? ─► words
                                      └─ no ──► words
```

**5. Practice for Ali.** You ask "الدولار النهاردة بكام". There are three paragraphs: (a) an English "Today one US dollar equals 47.6 Egyptian pounds", (b) an Arabic "سعر اليورو اليوم 51.2 جنيه", (c) an Arabic "تاريخ الدولار في مصر". Which one does word-matching put first, and which one does the meaning model put first? (Answer: words like (b) or (c), because they share "اليوم"/"الدولار". Meaning picks (a), because it really answers your question, even though it's in English.)

**6. New terms.**
| English | Egyptian Arabic | Meaning |
|---|---|---|
| embedding (fingerprint) | بصمة المعنى | a list of numbers that stands for what a text means |
| cosine similarity | تشابه الاتجاه | how much two fingerprints point the same way (0 to 1) |
| cache | النوتة / النسخة المحفوظة | answers kept on the laptop to reuse |
| merge / fusion | دمج النتايج | putting two sites' lists into one fair list |
| held-out set | اختبار مخبّي | test cases kept aside and checked only at the end |
| fallback | خطة بديلة | words are used when the meaning model can't run |
| preset | إعدادات الموديل | per-model settings the engine reads at start |

## Lesson 26 — Trusting a page: two sites, its own date, how reliable, and every [n] checked (R4: الدقة والثقة)

**1. What we built and why.**
*Analogy:* you're buying a used crane. A price in Liebherr's own catalogue, confirmed by two dealers, from last month, beats one man on a forum who "heard" a number in 2019. You'd also check the date on the paper and make sure the salesman's quote really is written on the sheet he shows you.
*Real thing:* a new engine file `app/engine/src/trust.rs` does exactly this, **by code, never by the model**:
- **B2 two sites:** a number gets ✓✓ only when 2 *different* sites hold it. `site_key` turns an address into the site's name (`de.mascus.com`, `mascus.de` → `mascus`), so the same site in two countries counts once.
- **B3 the page's own date:** taken from the page's data (publish date, `<time>` tag, or the date in its address), never from dates written in the text, and never guessed. For prices, rates and news, a page older than 6 months is "old".
- **B4 reliability:** each source gets points: maker/official 3, marketplace/news/encyclopedia 2, other 1, forum/social 0. It loses 1 point when old on a price question and gains 1 when another site agrees. ≥3 = high. `prefer` decides: the more reliable value wins; both are shown only when **both are high** (your note: "only if sure of both").
- **"Accurate from the first time" (your note):** from the search results, the most reliable sites are **read first**.
- **B5 every [n] checked:** each sentence that cites [n] must have its numbers in page n, and at least half its main words. An Arabic answer about an English page is checked by its numbers and Latin names (LICCON, Liebherr). If nothing exact can be compared, it says "unchecked" instead of pretending.

**2. The key code** (`trust.rs`, which value wins):
```rust
pub fn prefer(claims: &[Claim]) -> Pick {
    if claims.len() <= 1 { return Pick::Single(0); }              // nothing to choose
    let mut order: Vec<(usize, i32)> = claims.iter().enumerate()
        .map(|(i, c)| (i, claim_points(c))).collect();            // best source + 1 if 2 sites agree
    order.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));      // most points first
    let high: Vec<usize> = order.iter().filter(|o| Level::of(o.1) == Level::High).map(|o| o.0).collect();
    if high.len() >= 2 { return Pick::Both(high); }               // sure of both → side by side
    if order[0].1 > order[1].1 {                                  // one is clearly better → it wins
        return Pick::Winner { best: order[0].0, others: order[1..].iter().map(|o| o.0).collect() };
    }
    let top = order[0].1;                                         // a tie, not both sure → "Not sure"
    Pick::Unsure(order.iter().filter(|o| o.1 == top).map(|o| o.0).collect())
}
```

**3. Safety.**
- **No invented facts:** a sentence whose number isn't in the page it cites is flagged `number_missing`. A citation to a source that doesn't exist is `unknown_source`.
- **No invented dates:** a broken date (Feb 30) or a future date is skipped. No date → "date unknown".
- **Privacy:** everything runs on your laptop. Nothing new is sent anywhere; the same pages are just read more carefully.
- **Old saved chats still open:** the new fields have defaults (tested with the saved-chats generator).
- **Tested:** 4 generators × (10,000 normal + 10,000 HARD + 10,000 held-out) = 120,000 cases, all right. Variety in HARD mode is 70–100 %. 7/7 deliberate breaks were caught, plus "read most reliable first" (removed → test fails). The real-engine chat tests pass 8/8.
- **Two bugs found while testing:** "…€410,000. [1][2] Then…" glued two sentences together (fixed). And two generator mistakes, said openly: fake addresses like "capmas.gov.co.ae", and dice that went 0–4 instead of 0–3.

**4. How it looks.** The screens wait for your OK on the combined page (`mockups/r4_combined.html`). Today the model already *reads* the reliability of every source:
```
[1] Mascus — https://www.mascus.de/ltm-1100 (marketplace · dated 2023-01-10, old · reliability low)
[2] Liebherr — https://www.liebherr.com/… (maker's or own site · dated 2026-10-01 · reliability high)
[3] reddit — https://www.reddit.com/… (forum or social media · summary only · reliability low)
Rule: give the more reliable value; the other as "another site says … (less reliable)"; both only when both are high.
```

**5. Practice for Ali.** Three sources say a used LTM 1100-4.2 costs: €410,000 (mascus.com, Nov 2026), €410,000 (mascus.de, Nov 2026), €395,000 (truck1.eu, Oct 2026). Does €410,000 get ✓✓? Which value wins? (Answer: no ✓✓, because mascus.com and mascus.de are one site. Both values are marketplace with 2 points each, so it's a tie → both go under "Not sure". A second *different* site with €410,000 would make it win.)

**6. New terms.**
| English | Egyptian Arabic | Meaning |
|---|---|---|
| reliability | درجة الثقة | how much we can trust a source, worked out by code |
| citation | استشهاد / مرجع [n] | the [n] that says which page a fact came from |
| publish date | تاريخ النشر | the date the page itself says it was published |
| domain / site key | اسم الموقع | the site's name without www, country or sub-site |
| mutation check | اختبار الكسر المقصود | breaking the code on purpose to prove the tests notice |
| tie | تعادل | two values with the same points |

## Lesson 27 — The tester build: new screens without a new installer, safely (T1: نسخة التجربة)

**1. What we built and why.**
*Analogy:* your crane's control panel software can be updated by a USB stick from the factory. But you'd never plug in *any* stick: it must carry the factory's stamp, every file must match the factory's list, and if anything is off you keep the old software. And the update can change the panel's screens, never the hydraulics.
*Real thing:* a special **tester installer** (`--features tester`) can download the newest **screens** (the React part) that the build server made from the work branch, so you see a change in ~3 minutes instead of waiting for a whole Windows installer. The **engine** (search, models, files: the Rust part) never changes this way; if a change needs it, the app says "This needs a new installer". The normal installer has none of this: every tester command answers `not_tester`.
- The build server **signs** a list of every file (name, size, SHA-256 fingerprint) with a private key that lives only in GitHub's secret store.
- The app holds only the **public** half (`tester_public_key.txt`) and checks the stamp, then every file, before anything is unpacked.
- Your GitHub key (read-only, for the private project) is kept in **Windows Credential Manager**, never in a file, and is sent only to `api.github.com`.

**2. The key code** (`tester.rs`, `verify`, shortened):
```rust
let sig = parse_sig(&sig_bytes).ok_or(BundleError::BadSignature)?;     // the stamp file must be a real signature
key.verify_strict(&man_bytes, &sig).map_err(|_| BundleError::BadSignature)?; // stamp matches the exact list bytes
let m: Manifest = serde_json::from_slice(&man_bytes)?;                  // only now is the list trusted to read
if m.api != api { return Err(BundleError::NeedsNewInstaller { .. }); }  // screens made for another engine → refuse
for e in &m.files {
    if !safe_path(&e.path) || !listed.insert(e.path.clone()) { return Err(BadPath(..)); } // no "../", no doubles
    let b = raw.remove(&e.path).ok_or(FileMissing(..))?;                // listed file must be in the zip
    if b.len() as u64 != e.size || sha256_hex(&b) != e.sha256 { return Err(FileChanged(..)); } // and unchanged
}
if let Some((extra, _)) = raw.into_iter().next() { return Err(ExtraFile(extra)); } // nothing sneaked in
```

**3. Safety.**
- **Fake or changed screens:** refused (wrong stamp, one byte changed, a file added, removed, doubled, a `../` path, a link, a zip bomb over 60 MB / 3,000 files).
- **Your GitHub key:** in Windows' safe store; sent only to `api.github.com`; when GitHub redirects the download to its storage, the key is **not** sent there (a test breaks the code on purpose to prove this is caught). Read-only, this project only.
- **Half-written download:** unpacked to a `.part` folder and renamed only when complete.
- **Downloaded pages can't do more than the installer's own:** the same security rule (CSP), checked equal by a test.
- **Nothing is used by itself:** "Get newest" only downloads and checks; you press "Use them"; "Back" returns to the installer's screens.
- **The signing key** is not made yet: that needs your OK (it's a secret). Until then the section says "not set up" and accepts nothing.
- **Tested:** a generator of 32,500 bundles with 14 kinds of tampering: 100 % right, ~99.5 % different shapes. 6/6 deliberate breaks in the checks + 2 in the download were caught. End to end: the script packed the real 39 screen files and the app accepted them; a bundle signed by another key was refused.
- **GitHub minutes (your warning):** the Windows build now runs only on `main` or when started by hand; the screens build is started by hand only (~2–3 Linux minutes).

**4. How it looks.** Settings → Tester (only in the tester installer):
![Tester, newer screens found, Arabic dark](img/tester_found_ar_dark.png)
![Tester, no GitHub key yet, English light](img/tester_nokey_en_light.png)
```
build server ──signs list──► screens.zip ──download (key → api.github.com only)──► app
                                                          │ check stamp + every file
                                                          ▼
                                   screens/<commit>/  ──"Use them"──► window reloads
```

**5. Practice for Ali.** A bundle's list says `dist/index.html` is 1,204 bytes. Someone adds one space to that file and re-zips it, but keeps the old list and stamp. Which check refuses it, and what if they also change the list? (Answer: the size/fingerprint check → `FileChanged`. If they change the list too, the stamp no longer matches → `BadSignature`, because only the build server has the private key.)

**6. New terms.**
| English | Egyptian Arabic | Meaning |
|---|---|---|
| digital signature | توقيع رقمي | a stamp only the private key can make; anyone with the public key can check it |
| private / public key | مفتاح سري / مفتاح عام | the secret half signs, the public half only checks |
| SHA-256 fingerprint | بصمة الملف | a short code that changes completely if one byte of the file changes |
| manifest | قائمة الملفات | the list of every file with its size and fingerprint |
| Credential Manager | خزنة ويندوز | Windows' own safe place for passwords and keys |
| redirect | تحويل | when a server says "get it from this other address instead" |
| CI minutes | دقائق البناء | GitHub's free build time per month (2,000) |

## Lesson 28 — The checks Claude itself uses: copies, the exact model, "up to" (C1–C3: معايير Claude)

**1. What we built and why.**
*Analogy:* three dealers tell you a price. But two of them just forwarded the same WhatsApp message, so that's really one opinion. One quotes a price for the 5.2 while you asked about the 4.2. And one says "100 t" when the brochure says "*up to* 100 t". A careful buyer catches all three. Now the code does too.
*Real thing:* `app/engine/src/crosscheck.rs`, all by code:
- **C1 copies count once:** pages are cut into runs of 8 words. If half of the shorter page's runs are in the other page, it's a copy. Copies (and the same site) are one voice for ✓✓. The same fact *in other words* is real agreement and still counts.
- **C2 the exact model:** reads model names (LTM 1100-4.2, GMK5250L, QY25K, "الـLTM…"). A number in the answer must stand next to the asked model in the page, not next to another model of the same family.
- **C3 "up to / about / from" kept:** if every page gives the number with "up to / about / from" (English or Arabic, before or after it), the answer must keep that kind of word.

**2. The key code** (`crosscheck.rs`, C1):
```rust
pub fn same_origin(a: &str, b: &str) -> bool {
    let (sa, sb) = (shingles(a), shingles(b));            // every run of 8 words, as a short code
    let (small, big) = if sa.len() <= sb.len() { (&sa, &sb) } else { (&sb, &sa) };
    if small.len() < MIN_RUNS { return false; }           // a title or one table row is too short to judge
    let shared = small.iter().filter(|h| big.contains(h)).count();
    shared as f64 >= small.len() as f64 * COPY_SHARE      // half the runs shared → it's a copy
}
```

**3. Safety.**
- **No false ✓✓:** a copied article can't make a number look confirmed twice.
- **No wrong model's numbers:** a figure for the 1100-5.2 is flagged when you asked about the 4.2.
- **No lost "up to":** "100 t" when the page says "up to 100 t" is flagged (a crane's 100 t is only at short radius, so that matters).
- **When it can't tell, it doesn't accuse:** no model next to the number, or a different family (an engine name), means no flag.
- **Tested:** 3 generators × (10,000 normal + 10,000 HARD + 10,000 held-out) = 90,000 cases, all right. Variety 61–100 %. 7/7 deliberate breaks caught.
- **Bugs found while testing (all fixed):** "GMK  6300L" (two spaces) wasn't seen as a model; "ATF 100G-4" was cut to "ATF100G"; "الـGMK-5150L" (Arabic joined on) hid the model; "more." at a sentence end didn't match "more"; "from 473,000 €" (euro after the number) wasn't read as "from".
- **Said openly:** the older B5 generator had an answer that dropped "تقريبا" (about). The new check rightly flags that, so the generator's answer now says "حوالي" (also "about"), which also tests synonyms.

**4. How it looks.** Waiting for your OK: U9–U12 on https://claude.ai/artifact/GUf8xXSwTRXceuTvJwzTyf
```
Price  €410,000 [1][2][3] ✓✓ two sites      ← [3] is a copy of [2]: 3 pages, 2 voices
⚠ "The 4.2 has a 52 m boom [6]" — in [6], 52 m is next to the LTM 1100-5.2
⚠ [5] says "up to 100 t" — the answer dropped "up to"
```

**5. Practice for Ali.** A page says: "LTM 1090-4.2: max. 90 t. LTM 1100-4.2: max. 100 t." The answer says "The LTM 1100-4.2 lifts 90 t [1]." Which check fires, and what if it said "lifts 100 t [1]"? (Answer: C2, because 90 is next to the 1090-4.2. With "100 t", C2 is fine, but C3 fires: the page says "max.", so the answer should say "up to 100 t".)

**6. New terms.**
| English | Egyptian Arabic | Meaning |
|---|---|---|
| independent source | مصدر مستقل | a source that didn't copy another one |
| syndicated / copied article | مقال منقول | the same article printed on several sites |
| model code | كود الموديل | the exact name of a version, e.g. LTM 1100-4.2 |
| qualifier | كلمة تحديد | "up to", "about", "from": words that change what a number means |
| family | عيلة الموديل | the letters part, e.g. LTM, GMK |

## Lesson 29 — Money with your own rates, and why "Liebherr" is not a secret (المال بأسعارك)

**1. What we built and why.**
*Analogy:* when you change euros at the bank, the cashier uses *today's board*, not a number he remembers, and the receipt shows the rate. Our money tool works the same way: it uses only the rates you wrote down, and every answer shows which rate, from where and from which day.
*Real thing:* `app/tools/src/money.rs`:
- **Exact maths:** amounts are kept as fractions (e.g. 265500/1), never as computer "floats", so 0.1 + 0.2 is exactly 0.3.
- **Which rate:** the newest direct one (EUR→EGP). If there isn't one, the opposite one (EGP→EUR, so ÷). If there isn't one either, it goes through EGP, then USD. If there's still nothing, it says "no rate", never a guess.
- **Rounding:** half away from zero, to the currency's own decimals (2; Kuwaiti dinar 3).
- **Reads Arabic and English:** "٥ آلاف يورو بكام جنيه", "$1,250.50 in EGP". **Asks back** for "1.500" (1.5 or 1,500?), "دينار" alone, or no target currency.

*Also fixed today:* the planning model sometimes listed "ليبهير LTM 1100" as a *private name*, so the search stopped to ask you. Now code knows makers and model numbers are public. People and private companies stay protected.

**2. The key code** (`money.rs`, rounding):
```rust
pub fn show(&self, places: u32) -> String {
    let ten = BigInt::from(10).pow(places);              // 2 decimals → 100
    let two = BigInt::from(2);
    let (n, d) = (abs(&self.n), abs(&self.d));           // the exact fraction n/d
    let q: BigInt = (&n * &ten * &two + &d) / (&d * &two); // ×100, add ½, cut → half away from zero
    // … then commas: 265500.00 → "265,500.00"
}
```

**3. Safety.**
- **Money is never invented:** no rate in your list → it says so.
- **No silent guesses:** unclear numbers and currencies are asked back.
- **Old rates are visible:** each answer shows the rate's day (and on the screen options, an "old" tag).
- **Privacy:** rates stay on your laptop. Getting a rate from the internet (option M4) would follow your Internet setting.
- **Tested:** 30,000 generated questions + held-out set, 100 %. The expected answers come from separate whole-number maths. 5/5 deliberate breaks caught (one only after I added a case with both routes, EGP and USD). The public-names fix: 30,000 cases + held-out, and the real-engine chat now passes 6/6 full runs.
- **Bugs found:** two-word currencies split by extra spaces ("دينار  كويتي") were missed; "AC 100-4L" wasn't seen as a model number.

**4. How it looks.** Options waiting for your pick: https://claude.ai/artifact/CNZrSD8ga3QXkctchG28QV
```
5,000 EUR to EGP
5,000 EUR = 265,500.00 EGP
Rate 1 EUR = 53.10 EGP · NBE · 4 Dec 2026 · computed by code
```

**5. Practice for Ali.** Your list has EUR→EGP 53.10 and SAR→EGP 12.94, and nothing else. How many SAR is 200 EUR? (Answer: through EGP: 200 × 53.10 = 10,620.00 EGP; 10,620 ÷ 12.94 = 820.711… → 820.71 SAR.)

**6. New terms.**
| English | Egyptian Arabic | Meaning |
|---|---|---|
| exchange rate | سعر الصرف | how many of one currency you get for 1 of another |
| cross rate | سعر عن طريق عملة تالتة | converting through a third currency (EUR → EGP → SAR) |
| rounding half away from zero | تقريب النص لفوق | 2.005 → 2.01 |
| floating point | الأرقام العشرية بتاعة الكمبيوتر | the computer's fast but slightly inexact numbers, never used for money |
| public name | اسم عام | a maker or product name, safe to search |

## Lesson 30 — The research report screens: plan first, ✓✓, dates, "Why?", warnings (شاشات تقرير البحث)

**1. What we built and why.**
*Analogy:* a good engineer's site report. Before the visit, he shows you his checklist and you can cross out or add items. After it, every number has its source in brackets, each source has a date and a note on how far you can trust it, and a red box says "check these" for anything he couldn't back up. If two magazines printed the same article, he counts it once.
*Real thing* (Ali's OK on the R4 page, U1–U11):
- **U2 plan card:** before every Deep search (picked by you or by Auto), the app shows the questions. Untick, edit, or "+ Add a question" (up to 6), then **Start**. Nothing is searched before Start. Speed and Balanced show no plan. Private things still get the 🔒 card first.
- **U1 report card:** a Deep answer is framed as "📄 Research report" with "5 pages read · 5 used · 2 rounds · 2 min 40 s" (counted by code), then "Save as PDF".
- **U3:** ✓✓ = two different sites, ✓ = one site. **U9:** "[3] is a copy of [2], so it counts once".
- **U4:** each source shows its kind and the page's own date, or "date unknown"; "old" when it's over 6 months old for a price or news question.
- **U5:** "Reliability: high / medium / low" with **Why?** (kind, date, old, how many sites agree).
- **U7 / U10 / U11:** "⚠ Check these" lists sentences that code couldn't back up: a number not in the page, the number belongs to another model (LTM 1100-5.2), or "up to" was dropped.

**2. The key code** (`chatText.ts`, the warnings):
```ts
for (const c of cites ?? []) {
  const s = iso(quote(c.sentence));              // the model's sentence, cut at a word if long, kept straight in Arabic
  const [a, b] = (c.detail ?? "").split("|");    // e.g. "52|LTM1100-5.2" or "100|up_to" (made by code in Rust)
  if (c.state === "other_thing" && a && b)       // the number sits next to another model in that page
    out.push(t(lang, "web.cite.other", { s, n: iso(a), model: iso(b), src: src(c) }));
  else if (c.state === "qualifier_dropped" && a && QUAL[b])  // only known words: up_to / about / from
    out.push(t(lang, "web.cite.qual", { s, src: src(c), said: t(lang, QUAL[b], { n: iso(a) }) }));
}                                                // "ok" and "unchecked" give no warning
```

**3. Safety.**
- **Code decides, the screen only words it:** the counts, marks, dates and warnings all come from code. A date is never guessed: a broken date shows "date unknown".
- **Nothing searched before Start;** your added questions are sent exactly as you typed them (tidied spaces only).
- **Privacy:** the plan never skips the 🔒 private check.
- **PDF:** the print window is the app's own. **Not tested on Windows yet** (this server is Linux): to check on the PX13.
- **Tested:** 12 exact tests + 30,000 generated cases (10k normal, 10k HARD with extra spaces, direction marks, Arabic digits, emoji, long text; 10k held-out), 100 %, shape variety 100 %. 7 of 7 deliberate breaks caught. Real-engine test for the plan card.
- **Bugs found:** the real-engine test found that your 5th plan question was cut (the old limit was 4; now 6). The screenshot check found "1 rounds" / "١ جولات" (now "1 round", "جولة واحدة", "صفحتين"). The tiny model called the word "rate" a private name; code now knows everyday words aren't names (real test 8/8, was failing about 1 run in 5).

**4. How it looks.** `docs/img/r4_plan_ar_light.png` (plan card), `docs/img/r4_report_en_light.png` and `r4_report_ar_dark.png` (report).
```
📄 Research report
5 pages read · 5 used · 1 round · 2 s
… €410,000 [1][2][3] ✓✓ …
⚠ Check these
 • "It lifts 100 t [4].": [4] says "up to 100"; the answer dropped that word.
[3] is a copy of [2], so it counts once.
[5] forum.example · forum or social media · dated 1 Jun 2019 · old   Reliability: low  Why?
```

**5. Practice for Ali.** Three sources have the price €410,000: [1] mascus.com, [2] mascus.de, [3] a news site that copied [1] word for word. How many marks does the price get? (Answer: ✓ only. mascus.com and mascus.de are one site, and [3] is a copy of [1], so it's one voice.)

**6. New terms.**
| English | Egyptian Arabic | Meaning |
|---|---|---|
| plan card | كارت الخطة | the list of questions shown before a deep search |
| reliability | درجة الثقة | how far a source can be trusted, worked out by code |
| citation | إشارة للمصدر [n] | the [n] after a sentence, pointing to source n |
| qualifier | كلمة تحديد | "up to", "about", "from": words that change what a number means |
| print stylesheet | تنسيق الطباعة | rules that say what shows when a page is printed |

## Lesson 31 — Money in the chat: the model reads, code checks, the web gives the rate (الفلوس في الشات)

**1. What we built and why.**
*Analogy:* a smart assistant at the office and a strict accountant. You say "the part is 1.500 euro, how much in pounds?". The assistant understands you mean one thousand five hundred (a part price, written the European way). The accountant checks that "1.500" really is in your words and really can mean 1,500. He phones the exchange office for today's rate and does the multiplication himself, on paper. If the assistant isn't sure, nobody guesses: they ask you with buttons.
*Real thing* (Ali's OK on the money page, U1–U6, 2026-12-05):
- **U5 / M6:** the AI model reads the amount and the two currencies from your message and the chat (the plan step now has `amount_text`, `amount`, `read`, `sure`).
- **Code checks the model:**
  - `check_read`: the amount stands alone in your words, and the model's number is one way to read it ("1.500" → 1.5 or 1,500).
  - `check_currency`: each currency is named in the message or the chat. "دينار" alone can mean Kuwaiti, Jordanian or Bahraini, so those go into **Change**.
- **U2 / M2:** the rate comes from the web: open.er-api.com, "1 EUR = ? EGP" first (your U4 note: like typing "euro to SAR" in Google). If that fails, the opposite rate (÷); then through the US dollar. **✓✓** when a second site shows the same rate within 0.5 %.
- **U3:** code does the × and ÷ exactly (fractions, never rounding in the middle). The card shows the computation with the site's own rate, so the numbers add up.
- **U6:** no internet → the rate saved on the laptop, marked "may be old"; nothing saved → "I can't get the rate, I won't guess one".
- **U1:** the Money card shows: "I read … · Change", the big result, the rate with ✓✓/✓, the site and its update day, the steps (when not direct), and "Computed by code: …".

**2. The key code** (`src-tauri/src/money_turn.rs`, the model's reading checked by code):
```rust
let amount = money::check_read(text, &m.amount_text, &m.amount);   // in Ali's words? one way to read them?
let cf = money::check_currency(text, chat, f, false);                // "from" named in the message or chat?
let ct = money::check_currency(text, chat, t, true);                 // "to" (EGP may be meant without naming it)
match (amount, cf, ct) {
    (Ok((a, others)), Some(of), Some(ot)) if money::positive(&a) && f != t => {
        if !m.sure { return Some(Reading::Ask(/* the model's reading first, then the others */)); }
        return Some(Reading::Sure { amount: a, by: "model", /* + Change buttons */ });
    }
    (Err(money::ReadError::WrongValue), ..) => { /* ask with the real readings of his words */ }
    _ => {}                                                          // else: code's own reading, or ask
}
```

**3. Safety.**
- **Privacy:** only the two currency codes go online ("latest/EUR", "1 EUR to EGP"); your amount never does. A test checks every address that was asked for.
- **Never a made-up number:** an amount the model invents is refused (it isn't in your words). In the generator, 0 made-up amounts were used or offered.
- **Exact maths:** code does it, with exact fractions. Rounding happens once, at the end, half away from zero, to the currency's own decimals (3 for KWD, 0 for JPY).
- **Asks instead of guessing:** when the model says it isn't sure, or its reading fails the check.
- **Tested:**
  - 8 exact tests and a whole-turn test (online ✓✓, offline with a saved rate "may be old", offline with nothing → "won't guess").
  - 40,000 generated questions (10k normal, 10k HARD with Arabic digits, direction marks and odd spaces, 2 × 10k held-out): 100 % right, against an independent whole-number reference. Shape variety 99 %.
  - 9 of 9 deliberate breaks caught. Screen: 10 tests including 20k generated cards; 4 of 4 breaks caught.
- **Bugs found:**
  - The generator found that rates written with 3 decimals ("7.245 CNY", "0.709 JOD") were refused as "maybe 7,245?". Web rates are now read as machine numbers, and "0.xxx" is never thousands.
  - A mutation check found a zero amount could be "converted"; it now isn't.
  - The screen test found Arabic turned your "1.500" into "١٫٥٠٠"; your own words are now kept exactly.
- **The real model, measured honestly:** the tiny test models here (135M and 360M) could not write the plan at all (0 % read by the model). But 0 % were wrong: 100 % were asked or read safely by code. The real pass rate must be measured on the PX13 with the real Brain model.
- **Not built yet:** the bank's buy/sell line from the page (U1 mock-up, "when it differs").

**4. How it looks.**
- `docs/img/money_card_ar_light.png` / `money_card_en_dark.png`: Ali's example.
- `money_ask_ar_dark.png`: "which dinar?" with buttons.
- `money_via_en_dark.png`: through the US dollar, step by step.
```
💡 I read “1.500” as 1,500.00 euro.  Change: [1.5 euro → Egyptian pound]
1,500.00 EUR = 78,967.93 EGP
Rate: 1 EUR = 52.6453 EGP  ✓✓ the same rate on xe.com
open.er-api.com · updated 5 Dec 2026
🧮 Computed by code: 1,500.00 × 52.645284 = 78,967.93
```

**5. Practice for Ali.** The rate site says 1 USD = 0.9213 EUR and 1 USD = 3.75 SAR. How many riyals is 100 euro? (Answer: 100 ÷ 0.9213 × 3.75 = 407.03 SAR. Divide first, because the first rate goes the other way: from dollars to euros.)

**6. New terms.**
| English | Egyptian Arabic | Meaning |
|---|---|---|
| exchange rate | سعر الصرف | how much of one currency buys 1 of another |
| opposite rate | السعر العكسي | the same rate the other way round (1 ÷ it) |
| cross rate | سعر عن طريق عملة تالتة | two rates through a third currency (here the US dollar) |
| check (of the model) | مراجعة الكود للموديل | code makes sure the model's reading is really in your words |
| machine number | رقم مكتوب للكمبيوتر | "7.245" from a website: always a decimal point, never thousands |
| mutation check | اختبار التخريب المقصود | break the code on purpose; a good test must fail |

## Lesson 32 — Hijri dates and Egypt's holidays by code (التاريخ الهجري وإجازات مصر)

**1. What we built and why.**
*Analogy:* a printed wall calendar that has both the Gregorian and the Hijri date in each square, with the holidays in red. Nobody "guesses" what's in a square: it is printed from a table. The moon holidays are printed in pencil, because Egypt announces them after the moon sighting.
*Real explanation:* the AI model must never guess a date. A new tools module (`app/tools/src/hijri.rs`) converts Hijri ↔ Gregorian with the official Saudi Umm al-Qura table (from the Unicode ICU4X library), reads dates you type in Arabic or English, and lists Egypt's public holidays for any year: fixed days, Sham el-Nessim (computed from the Coptic Easter), and moon days marked "expected".

**2. The key code** (`app/tools/src/hijri.rs`)
```rust
pub fn from_hijri(h: HijriDate, calc: Calc) -> Result<Date, HijriError> {
    if !(1..=12).contains(&h.month) || !(1..=30).contains(&h.day) {
        return Err(bad());                       // month 13 or day 31: refused
    }
    let iso = match calc {                       // the library does the calendar
        Calc::UmmAlQura => IcuDate::try_new_hijri_with_calendar(h.year, h.month, h.day,
                               Hijri::new_umm_al_qura()).map(|x| x.to_calendar(Iso)),
        Calc::Tabular => /* fixed 30-year cycle */ ...,
    }.map_err(|_| bad())?;                       // 30 Shaban in a 29-day Shaban: refused
    if to_hijri_iso(&iso, calc) != (h.year, h.month, h.day) {
        return Err(bad());                       // safety net: never silently move a day
    }
    ...                                          // turn it into our normal date type
}
```
- The day is **refused, never moved**: "30 Shaban 1447" doesn't become "1 Ramadan".
- `Kind::Moon` on a holiday means "expected": Egypt's sighting can make it one day different.

**3. Safety.**
- *Wrong dates* would mean wrong deadlines and wrong pay for holiday work. So the tests check against our **own separate maths** (a textbook formula, Gauss's Easter formula) and 10 published Saudi dates, not against the library itself.
- *Unclear text is refused:* "15/9/1447" without "هـ" or "AH" could be a Gregorian date, so the app asks instead of guessing.
- *Honest limits:* outside 1882–2174 Umm al-Qura is only an estimate (`in_table` says so). Holidays can be moved by government decree; the answer says so.
- Nothing is sent anywhere: it's all on the laptop, no internet.
- **Tested:** 10,000 + 10,000 held-out cases and 2,500 on every run, 100 %. The generator found 10 real reading bugs (like "1447" read as 147, and the Egyptian "ربيع تاني" not understood), all fixed. 9 of 10 deliberate breaks were caught.

**4. How it looks.** The options page with six pictures: https://claude.ai/artifact/EKx1zJp9r6JUXi9LonKJqC (`mockups/hijri_options.html`). Not in the chat yet: you pick first.
```
You:  When is 1 Ramadan 1448?
App:  Monday 8 Feb 2027
      1 Ramadan 1448 AH · 65 days from today · Umm al-Qura · expected
```

**5. Practice for Ali.** March 2027 has 31 days. Fridays and Saturdays are 8 days, and Eid al-Fitr is expected on Tue 9, Wed 10 and Thu 11 March. How many working days are there? (Answer: 31 − 8 = 23, then 23 − 3 = 20.)

**6. New terms.**
| English | Egyptian Arabic | Meaning |
|---|---|---|
| Hijri calendar | التقويم الهجري | months from the moon, 354 or 355 days a year |
| Umm al-Qura | تقويم أم القرى | Saudi Arabia's official computed Hijri table |
| tabular calendar | التقويم الحسابي | a fixed 30-year rule, no moon sighting |
| moon sighting | رؤية الهلال | how Egypt (Dar al-Ifta) starts each month |
| oracle | مرجع مستقل | separate maths the tests compare against |
| expected date | تاريخ متوقع | computed now, may move by a day when announced |

## Lesson 33 — Hijri dates in the chat: Egypt's date from the web, the laptop as backup (التاريخ الهجري في الشات)

**1. What we built and why.**
*Analogy:* you ask two friends in Cairo "what's the Hijri date today?". If both say the same, and both say it about *today* (not an old message), you believe them. If one is missing or they disagree, you look at the printed wall calendar instead, and say "the calendar says this; Egypt can be one day different". When Egypt's month starts a day later than the calendar, you write the change in pencil on the calendar once, and every page after follows it.
*Real explanation:* Ali picked H1–H5 (2026-12-05). Now the chat:
- **U1 today's Hijri date:** searches one fixed line (`التاريخ الهجري اليوم في مصر`, nothing about Ali), asks first when Internet is Off. A page counts only if it names today's Gregorian date and gives one Hijri date within a day of the laptop. Two different sites must agree, and no site may say another date. Otherwise the laptop answers (Umm al-Qura) and says why: no internet, sites not sure, or "you chose".
- **"Use Egypt's date for this month":** one tap saves a fix. A month must stay 29 or 30 days, so moving one month's start can *force* the months next to it to move too. The card lists those months before Ali taps.
- **U2 / U4 / U5** (convert, holiday list, working days) are on the laptop, by code. "How many working days in March 2027?" now works too (it wasn't read before; found from Ali's own example on the approved page).
- **U3 Settings → Dates:** calendar, the per-month Egypt fix (asks first when it moves other months), what today is with your fixes. **U6:** the Hijri line under date answers is a switch, **off** until Ali turns it on.

**2. The key code** (`app/tools/src/hijri.rs`, `Fixes::set_deduced`, shortened)
```rust
for _ in 0..12 {                                  // walk to the neighbour months, at most a year
    let days = next.days_in(chk.0, chk.1, calc)?;  // how long is that month now?
    if (29..=30).contains(&days) { break; }        // fine: stop moving months
    let step = match (days, back) {                // 31 days: the month before starts a day later
        (31, true) | (28, false) => 1,             // 28 days: the other way
        (28, true) | (31, false) => -1,
        _ => return Err(Length { .. }),
    };
    let new = next.get(nb.0, nb.1).unwrap_or(0) as i64 + step;
    if self.get(nb.0, nb.1).is_some() || !(-1..=1).contains(&new) {
        return Err(Length { .. });                 // never moves a month Ali set himself
    }
    next.0.insert(nb, new as i8);                  // a forced move, reported to Ali
}
```
- Code decides the exact thing (which months must move); the screen only shows the list and asks.
- A refusal changes nothing (the work is done on a copy, `next`).

**3. Safety.**
- *Privacy:* only the fixed search line goes out; the test checks nothing else was sent. Internet Off → it asks first.
- *Wrong dates from the web:* an old page (no today's date), a far-off date, one site only, or sites disagreeing → not trusted; the laptop answers and says so. Tested with a generator of fake search pages: 10,000 + 10,000 held-out + 2,500 every run, 100 %.
- *Impossible months:* every fix keeps every month 29–30 days; a set saved on disk is checked whole when read back (a hand-edited file can't make a 31-day month). Checked by a 10,000 + 10,000 generator; every refusal is checked by brute force (no other choice of fixes would have worked).
- *Mistakes found and fixed, each with a test:* a page with two Hijri dates in a row ("30 صفر 1464هـ 1 ربيع الأول 1464هـ") lost the first one; Egypt's "day 30" when the calendar's month has 29 days gave no working fix; "working days in March 2027" and "في يونيه سنة 2033" were not read.

**4. How it looks.** `docs/img/dates_web_ar_light.png` (Egypt's date, ✓✓ two sites, the Saudi table's 25, the months the button moves), `dates_holidays_en_light.png`, `dates_working_en_dark.png`, `dates_settings_ask_ar_dark.png`.
```
You:  النهارده كام هجري؟
App:  ٢٤ جمادى الآخرة ١٤٤٨ هـ
      السبت ٥ ديسمبر ٢٠٢٦ · في مصر  ✓✓ موقعين متفقين
      الجدول السعودي (أم القرى) بيقول ٢٥ جمادى الآخرة ١٤٤٨ هـ.
      [استخدم تاريخ مصر للشهر ده]   [1] dar-alifta.org  [2] ahram.org.eg
```

**5. Practice for Ali.** Umm al-Qura says Jumada al-Ula 1448 has 30 days. If Egypt starts Jumada al-Akhirah one day *later*, how long is Jumada al-Ula in Egypt? (Answer: 31 days, which is impossible, so Jumada al-Ula must also start a day later. That's why the button moves more than one month.)

**6. New terms.**
| English | Egyptian Arabic | Meaning |
|---|---|---|
| fallback | خطة بديلة | what the app does when the first way fails (no internet → the laptop) |
| forced change | تغيير إجباري | a change that must happen so the rules stay true |
| brute force | تجربة كل الاحتمالات | trying every choice to prove none would work |
| held-out set | مجموعة اختبار جديدة | test cases never used while fixing bugs |
| preview | معاينة | the screen in a browser with example data, for pictures |

## Lesson 34 — The bank's buy/sell line under the money answer (سعر البنك شراء وبيع)

**1. What we built and why.**
*Analogy:* the money changer's board shows two prices for the dollar: what he **pays you** (buy / شراء) and what he **charges you** (sell / بيع). The "market rate" on the news sits between them. You only trust a board that hangs in a **real bank**, shows prices for **the currency you asked about**, has the buy price **below** the sell price, and is **close to today's news rate**. A board from last year, or a number that's really the date, gets ignored.
*Real explanation:* U1 on the money page (Ali's OK, 2026-12-05) had one line not built yet: "🏦 At the bank: buy 53.00 / sell 53.20 → 265,000.00 to 266,000.00 EGP". Now, when one side of the question is Egyptian pounds, the app:
- searches `EUR EGP bank buy sell rate` (only the two codes go online, never Ali's amount);
- keeps only results from a fixed list of Egyptian bank sites (`BANKS`: cbe.org.eg, nbe.com.eg, banquemisr.com, …); a forum or news site never counts;
- reads the buy and sell numbers from the snippet, or opens up to 2 bank pages;
- checks them by code, then works out Ali's amount at both prices exactly.
If nothing passes every check, there is simply no 🏦 line. It never guesses one.

**2. The key code** (`app/desktop/src-tauri/src/money_turn.rs`, `bank_quote`, shortened)
```rust
for start in named_at(&t, foreign) {                // each place the page names the currency
    let end = next_other_currency.min(start + 400); // stop before another currency's prices
    let win = &t[start..end];
    let (Some(buy), Some(sell)) = (find(BUY), find(SELL)) else { continue };
    let ordered = buy <= sell;                      // a bank never buys above its sell price
    if ordered && near(&sell, &buy, 30)             // spread at most 3 %
        && near(&buy, mid, 30) && near(&sell, mid, 30) // both within 3 % of today's rate
    { return Some((buy, sell)); }
}
None                                                // anything else → no line, no guess
```
- `named_at` accepts the code (USD) or a clear name (US Dollar, الدولار الأمريكي), with أ/إ/آ = ا.
- "53,10" is refused: a comma could mean thousands or decimals, so the code doesn't pick one.
- `bank_line` then does EUR → EGP as amount × buy … amount × sell, and EGP → EUR as amount ÷ sell … amount ÷ buy (exact fractions, half-up to 2 decimals).

**3. Safety.**
- *Privacy:* only currency codes are searched. A test checks every URL sent and that the amount never appears in one.
- *Wrong numbers:* the generator plants 6 traps: buy and sell swapped, only another currency's prices, last year's price (36 % lower), a date and a percentage after the words, no sell price, and comma decimals. Each must give **no line**. Main 10,000 + held-out 10,000, normal and HARD (Eastern digits): 40,000/40,000. A 2,500 sample runs every time.
- *Wrong maths:* 10,000 amounts checked against whole-number arithmetic written separately in the test.
- *Fake banks:* `nbe.com.eg.evil.com` and `fakenbe.com.eg` are refused (exact site or a real sub-site only).
- *Bug found by the generator:* "الجنيه الإسترليني" (with إ) wasn't recognised because the name list spells it with ا. The fix treats أ/إ/آ as ا, ة as ه and ى as ي.
- *Mutation check:* 4 planted bugs (order check removed, today's-rate check removed, window not stopped at the next currency, comma read as a decimal point) were each caught.
- *Honest limit:* the bank sites couldn't be opened from the build server, so the reader was written for the usual "Buy 48.45 Sell 48.55" / "شراء … بيع …" wording, not one bank's exact page. If a bank shows only a table without the words, there's no line (safe), and we'll adjust after a real try on the PX13.

**4. How it looks.** `docs/img/money_card_ar_light.png`:
```
١٬٥٠٠٫٠٠ يورو = ٧٨٬٩٦٧٫٩٣ جنيه
🧮 محسوب بالكود: ١٬٥٠٠٫٠٠ × ٥٢٫٦٤٥٢٨٤ = ٧٨٬٩٦٧٫٩٣
🏦 في البنك (nbe.com.eg): شراء ٥٢٫٥٥ / بيع ٥٢٫٧٥ ← من ٧٨٬٨٢٥٫٠٠ لـ ٧٩٬١٢٥٫٠٠ جنيه
```
(The preview's bank prices are example numbers, not a real bank's.)

**5. Practice for Ali.** The bank buys the dollar at 48.45 and sells it at 48.55. You have 10,000 EGP and want dollars: which price does the bank use, and how many dollars do you get? (Answer: the **sell** price, because the bank is selling you dollars. 10,000 ÷ 48.55 = 205.97 USD.)

## Lesson 35 — Skills: reading Claude-format skill files and picking one (المهارات)

**1. What we built and why.**
*Analogy:* a workshop has a shelf of instruction cards: "How to write a crane quote", "How to check a crane every morning". Each card has a **title** and a **one-line "use me when…"** on top, then the steps. When a job comes in, the foreman reads only the top lines and takes the one card that clearly fits. If two cards fit about equally, he asks instead of guessing.
*Real explanation:* `app/engine/src/skills.rs` reads a skill's `SKILL.md` in the same format Claude uses (an open format, agentskills.io), so one skill works in both places. A header between two `---` lines holds `name` and `description`, and the instructions follow. Code checks the name rule (lowercase letters, digits and hyphens, at most 64), that the description is 1–1,024 characters, that no key appears twice, and that the header is not broken. Then `pick` makes a fast first choice by words (English and Egyptian Arabic). It is **sure** only when one skill clearly wins. Otherwise it says **unsure** and lists the candidates, so the manager model or Ali decides. The screens wait for Ali's pick on the options page (K1–K4).

**2. The key code** (`skills.rs`, `pick`, shortened)
```rust
let rare = |w| 1.0 / (how many skills use this word);   // "crane" in 3 skills counts less
for each skill: score = Σ rare(w) for the request's words found in its name + description;
match best two {
    best has ≥ 2 matching words && best ≥ 2 × next  => Pick::Sure(best),
    nothing matched                                  => Pick::None,
    _                                                => Pick::Unsure(close ones), // never a guess
}
```
- Arabic spellings are made the same first: أ/إ/آ → ا, ة → ه, ى → ي, "ال" taken off, so "الونش" and "ونش" match.
- The "2 ×" was **measured**, not guessed: 1.5× gave 14 sure-and-wrong picks in 11,001, 2× gave 10, and 2.5× gave 5 but settled 8 % fewer on its own.

**3. Safety.**
- *Scripts:* a skill folder may contain programs. `has_scripts` finds them (.py, .ps1, .exe…, any depth; a folder too deep counts as "has scripts"), and the app must ask Ali before running anything. Reading a skill never runs it.
- *Broken files:* a skill that is half wrong is refused whole, with the reason. **Bug found by the generator:** a file that forgot its closing `---`, with a `---` lower down, silently swallowed one line of instructions into the header. Now any line in the header that isn't `key: value` refuses the file.
- *Size:* SKILL.md over 256 KB is refused (it can't fill memory).
- *Tests:* reading: 10,000 + 10,000 held-out + 2,500 every run, normal and HARD (BOM, Windows line ends): 45,000/45,000. Generator fixed openly: some "bad names" it made were actually valid. Mutation check 5/5 caught. Picking, on 10 skills from Ali's work: off-topic requests ("الجو عامل ايه") picked **0** skills (2,944 tried). On-topic: **54 %** settled by words alone; **0.09–0.14 %** sure and wrong (all with a stray word from another job, e.g. "crane quotation please hooks"); the rest go to the model as "unsure" with the right skill listed 98 % of the time.

**4. Practice for Ali.** Write a SKILL.md for "Turkish practice" with a name and a description that follow the rules. Then check: is `Turkish_Practice` a valid name? (No: capitals and `_` aren't allowed. Use `turkish-practice`.)

## Lesson 36 — Memory: what the app remembers, safely on the laptop (الذاكرة)

**1. What we built and why.**
*Analogy:* a good secretary keeps a notebook about your clients ("Al-Sayer pays after 30 days") and your prices. You can open the notebook any time, cross things out, or fix them. Crossed-out lines go to the back page first, so a mistake can be undone. The secretary **never writes down your bank PIN**, even if you say it out loud.
*Real explanation:* `app/desktop/src-tauri/src/memory_store.rs` is the store under the Memory screen (the screens wait for Ali's pick, M1–M4). Facts live in one file, `memory.json`, on the laptop only, each with a group (prices, clients, companies, people, preferences, other). It can add (the same fact twice is kept once, even with ى/ي or extra spaces), edit, delete (to trash), undo, empty the trash, and search in any Arabic spelling. `forget` is just a search: the screen shows what would go and asks first.

**2. The key code** (`memory_store.rs`, `save`, the safe write)
```rust
let tmp = self.path.with_extension("json.tmp");
std::fs::write(&tmp, serde_json::to_vec_pretty(m)?)?;          // 1. write a new copy beside it
if self.path.exists() {
    std::fs::copy(&self.path, self.path.with_extension("json.bak"))?; // 2. keep the previous version
}
std::fs::rename(&tmp, &self.path)?;                            // 3. swap in one step
```
- If the laptop turns off during step 1, the real file is untouched; a leftover `.tmp` is ignored.
- `rename` replaces the file in one step, so there's never a half-written memory file.

**3. Safety.**
- *Secrets never stored:* `secret_kind` refuses text with password words (English and Arabic: كلمة السر، الباسورد، الرقم السري…, matched as whole words, so "hotpot" doesn't trip "otp"), long key-like strings, and card numbers (checked with the Luhn rule, with spaces, dashes or Arabic digits). Generator: **15,000/15,000** refused; **0 of 25,000** normal facts (phone numbers, prices, plates, invoice dates) wrongly refused.
- *Money:* `is_price` spots a number with a currency, so the screen can ask before saving a price (that's M4 on the options page; Ali decides).
- *A broken file is never overwritten:* if `memory.json` can't be read, or was hand-edited into duplicate ids, the store reports it and changes nothing.
- *Tests:* 2,000 random sequences of 30 actions every run (10,000 + 10,000 held-out with `--ignored`), each compared after **every step** with a separate simple model: 22,000 sequences, 100 %. Mutation check 5/5 caught (no duplicate check, delete without trash, no card check, no file check, search without Arabic spelling matching).
- *Privacy:* nothing here goes online. Backups (Phase 1 "automatic backups") will copy this file like the others.

**4. Practice for Ali.** Which of these will the memory refuse, and why? (a) "Hassan's phone 01012345678" (b) "Visa 4111 1111 1111 1111" (c) "الباسورد Nile2026". (Answer: (b) passes the card check, (c) has a password word. (a) is kept: an 11-digit phone number is not a card.)

## Lesson 37 — The maths solver: exact answers by code, every one checked (حلّال الرياضة)

**1. What we built and why.**
*Analogy:* a good maths teacher never just writes the answer. After solving x² − 5x + 6 = 0, they **put 2 and 3 back** into the equation and see 0. After an integral, they **differentiate it back** and get the question again. And when an equation has no neat formula, they say "about −1.167" instead of pretending.
*Real explanation:* `app/sidecar/maths/solver.py` is the first part of the **Python helper (sidecar)** from the stack decision. It uses SymPy (BSD licence, pinned 1.14.0 in `app/sidecar/requirements.txt`). The model's only job (later, in the chat) is to turn Ali's words into a small request like `{"op": "solve", "expr": "x² − 5x + 6 = 0"}`. Code does the maths: equations and systems, derivatives, integrals (with or without limits), limits, determinants, inverses, simplify/factor/expand. Every answer comes back as **exact**, **approximate** (said openly) or **can't**, with `checked: true/false`. The screens wait for Ali's pick (X1–X4).

**2. The key code** (`solver.py`, the check after solving, shortened)
```python
coeffs = [complex(c) for c in sp.Poly(e, x).all_coeffs()]
vals = [sp.N(r, 60) for r in sols]                   # each root to 60 digits
ok = all(abs(mpmath.polyval(coeffs, v)) < 1e-9 * scale for v in vals)   # put back → ~0
for r in sols:
    txt = show(r)
    if len(txt) <= 60: answers.append(f"x = {txt}")  # short exact formula: show it
    else: answers.append(f"x ≈ {sp.N(r, 8)}")         # page-long formula: show the value, marked ≈
```
- The check uses mpmath (a separate number library), not the same SymPy step that found the answer.
- A cube-root formula half a page long helps nobody, so it's shown as a decimal and the answer is labelled "approximate".

**3. Safety.**
- *The text is never run as code.* `check_tokens` lets through only numbers, single letters, known functions (sin, log, sqrt…) and maths signs. Then "xy" is split into x·y, so no new names can appear. A fuzzer tried **20,028** texts, including `__import__('os')`, `open('pwned.txt','w')` and `9^9^9^9`: 588 were read as plain maths, the rest were refused, and nothing ran (no file appeared).
- *Can't hang the app:* sizes and powers are capped (400 characters, power ≤ 200, no power of a power), and each request runs in its own process that's stopped after 10 seconds.
- *Bugs found by the tests and fixed:* "nu" became one unknown named "nu" (now n·u); "∫ 5 dx" was refused (now uses x); SymPy's general solver took **over 8 minutes** on some degree-5 equations (now exact roots first, then numeric: slowest 0.18 s); the "put it back" check simplified huge formulas for minutes (now 60-digit numbers).
- *Tests* (`app/sidecar/maths/test_solver.py`): answers come from how each problem was **built** (pick roots → expand; pick a solution → make the equations; pick F → differentiate by hand rules), never from SymPy. 2,050 every run; main **15,000** + held-out **15,000**: 100 %. Mutation check 4/4 caught (one survivor showed the first safety check had no test of its own; a test was added).
- *Not done yet:* wiring into the chat (the model writes the request, Rust starts the helper), and packing Python into the installer (PyInstaller, to be proven on the PX13 against Windows Defender).

**4. Practice for Ali.** Solve 2x + 3 = 7 by hand, then "put it back": does 2·2 + 3 really give 7? Now try x² = −4: what does the solver say? (Answer: x = −2i and x = 2i. There's no real answer, and the complex ones are exact.)

## Lesson 38 — Skills like Claude: the AI picks, code checks (المهارات زي Claude)

**1. What we built and why.**
*Analogy:* a new engineer joins your company. On day one, you don't make him read every procedure book. You give him the **table of contents**: one line per procedure ("Crane quotation: use when a client asks for a price"). When a job comes in, **he** decides which procedure fits, opens only that one, and opens its appendix (the rate sheet) only if the steps say so. The safety officer (code) only checks that the procedure he opened really exists, and keeps the dangerous tools locked.
*Real explanation:* your picks were AI1, K-AI and K-U1 to K-U5 (2026-12-05: "exactly like Claude").
- **K-AI and K-U2 (`chat.rs`, `skill_step`):**
  - Before each answer, the model sees only each switched-on skill's **name and description** and answers `{"skill": "<name>"}` or `{"skill": "none"}`.
  - The old word match is now only a **hint** in that request.
  - Code checks the answer is an exact, switched-on name. Only then is `SKILL.md` read (📖 "Reading skill: …").
  - Extra files are read only if the model names them (📄), at most 3, text only, 64 KB each.
  - Scripts are **never run**: ⏳ "they wait for the locked code box".
- **K-U1 (`SkillsScreen.tsx` + `skills_store.rs`):**
  - The Skills screen lists your skills and the built-in ones, each with On/Off and Show instructions.
  - Upload takes a `.zip` or `SKILL.md` made in Claude.
  - Remove and Replace ask first, and the old copy goes to the skills trash.
- **K-U3:**
  - "+ Create with AI" opens the chat with "Make a new skill". The built-in `skill-creator` skill asks a few questions, writes the skill, tries it on 3 examples, and puts it in a ```skill block.
  - Code checks that block, and a card offers **"Save to my skills"**. Only your tap saves it.
- **K-U4:** "Download for Claude (.zip)" saves to `Documents/Super App/Skills/<name>.zip`, never over an existing file.
- **AI1** is now written in `CLAUDE.md` and `docs/PRINCIPLES.md`: the AI does the work, and code checks the exact things.

**2. The key code** (`chat.rs`, `skill_step`, shortened)
```rust
let menu = names_and_descriptions_of_switched_on_skills();        // level 1: never the instructions
let hint = skills::pick(&bags, text);                              // word match = only a hint
let raw  = ask_model(skills::pick_messages(&menu, &hint, &history, text), 80)?;
let name = skills::parse_pick(&raw, &names)?;                      // code: exact real name, or nothing
let skill = store.read(&name).ok()?;                               // level 2: SKILL.md
emit(Skill { step: "read", name });                                // 📖 on screen
for f in parse_files(&ask_model(files_messages(..), 120)?, &readable) {
    files.push(store.read_file(&name, &f)?);                       // level 3: only listed text files
}
if row.has_scripts { emit(Skill { step: "scripts_wait", .. }); }   // ⏳ never run here
Some(skill_note(&name, &skill.body, &files))                       // what the answering model reads
```
- `parse_pick` accepts JSON with fences, `<think>` text, other capital letters, or spaces around it. A made-up name ("crane-quote") or a switched-off one gives **nothing**: it never guesses.
- `skill_note` caps the instructions at 12,000 characters and says when it cut them. It also says a skill can't change the safety rules.

**3. Safety.**
- *Upload safety (`import_zip`):*
  - **No path outside the folder:** `../`, `/abs`, `C:` and `..\` are refused.
  - **No links:** symbolic links are refused.
  - **Size limits:** at most 200 files and 20 MB unpacked. A file's declared size is checked first, and the real bytes are counted too, because a "zip bomb" can lie about its size.
  - **One skill per .zip.**
  - **Nothing half-made:** the upload is written to a temp folder, then moved into place in one step.
  - **Mac junk is skipped:** `__MACOSX` folders and `.DS_Store` files are left out.
- *Never deleted for good:* Replace and Remove move the old folder to `skills/.trash/`.
- *Built-in skills* can be switched off but not replaced or removed.
- *Bugs found by the tests and fixed:*
  - Two removes in the same millisecond tried to use the same trash name and failed. The name now gets `-1`, `-2`…
  - With Windows line ends, hiding the ```skill block left 4 blank lines.
  - Older than today: on a narrow window, every screen scrolled sideways (458 px in 390 px). Fixed once in the shared layout rule.
- *Tests:*
  - **Store generator:** 2,500 every run + 10,000 + 10,000 held-out = **22,500/22,500**. It mixes good uploads with 11 kinds of trap, half of them HARD (BOM, Windows line ends, invisible direction marks, emoji, Arabic digits). It also proves nothing was written outside the skills folder and no temp folder was left behind.
  - **Model-reply checker:** 22,500/22,500 across 90 different reply shapes.
  - **Pretend-engine chat tests (4):**
    - the pick request holds no instructions;
    - a made-up or switched-off name loads nothing;
    - scripts are not read and not run;
    - with no skills on, no extra request is made.
  - **Screen lines:** 22,500 in both languages.
  - **Screenshots:** EN/AR, light/dark, 1280 and 390 px.
- *Not measured yet (honest):* **how often the real models pick the right skill.** The checks above test the code around the model, not the model's own choice. That needs the PX13 with real models. Each pick and its time is written in "What the app decided" as `skill … pick_ms:…`.

**4. How it looks.** `docs/img/skills_screen_ar_dark.png` (Skills screen), `docs/img/skills_creator_en_light.png` (the creator's answer with "Save to my skills"), `docs/img/skills_quote_ar_light.png` (📖 reading the skill, 📄 reading its rate file).
```
Ali: "عرض سعر ونش ٥٠ طن"
  → model sees:  crane-quotation: Write a crane rental quotation…   (names + descriptions only)
  → model says:  {"skill": "crane-quotation"}   → code: real + switched on ✓
  → 📖 Reading skill: crane-quotation → 📄 Reading reference/rates.md → answer
```

**5. Practice for Ali.** In Claude, make a small skill (for example `turkish-practice`), download it as a `.zip`, and upload it on the Skills screen. Then ask the chat something that fits it, and watch for the 📖 line. Then switch it Off and ask again: the 📖 line should not appear.

**6. New terms.**
- skill / مهارة: an instruction file for one kind of job.
- description / الوصف: the one line the AI reads to decide.
- progressive loading / تحميل على مراحل: names first, the instructions only when picked, extra files only when needed.
- zip bomb / قنبلة zip: a tiny .zip that unpacks into something huge.
- path traversal / الخروج من الفولدر: a file name like `../x` that tries to write outside its folder.
- trash / سلة: where removed things wait, so nothing is lost by mistake.
- built-in / جاهزة مع التطبيق: comes inside the app.
- hint / تلميح: a suggestion the AI may ignore.

## Lesson 39 — The AI calls its own tools, like Claude (الذكاء الاصطناعي بيستخدم أدواته بنفسه)

**1. What we built and why.**
*Analogy:* a site engineer with a calculator and a notebook in his pocket. You ask him a hard question; **he** decides to take out the calculator, types the numbers, reads the result and explains it to you. When you tell him "Al-Sayer pays after 30 days", **he** writes it in his notebook. The site manager (code) checks the paper he hands you: if a number on it isn't from the calculator or from what you said, he sends it back to be corrected.
*Real explanation:* your picks were AI1 + X-AI + M-AI (2026-12-05, OK).
- **The tool loop (`engine/src/agent.rs`):** the model gets a list of tools (name, when to use it, its inputs). When it needs one it sends a "tool call"; the app runs it and gives the result back; the model reads it and continues, up to 6 rounds (the last one without tools, so it must answer). Two ways to call are understood: the engine's own `tool_calls`, and text `<tool_call>{…}</tool_call>` (hidden from the screen while it streams).
- **Three tools (`src-tauri/src/tool_box.rs`):**
  - `maths` → the SymPy helper (Lesson 37): exact answers, each one put back into the question to check it.
  - `remember` → the memory store (Lesson 36): the **model** decides what is worth keeping, its group and its wording; code stores it safely.
  - `recall` → searches memory (any Arabic spelling).
- **Code checks the answer (AI1):** every number in the final answer must be in a tool's result, your message, or today's date. If one isn't, the model is told which ones and answers once more: either a correction (shown as **✎** under the answer) or "OK" (shown as ⚠ "the AI says it worked it out").
- **On screen:** 🧮 "Maths: … → x = 10 ; x = 15 · ✓ checked", 🧠 "Remembered (prices): … · **Undo**", 🔎 "Looked in memory for …: 2 found", and the check line. Reopened chats show exactly the same.

**2. The key code** (`chat.rs`, `answer_with_tools`, shortened)
```rust
let end = agent::run(send, model, messages, &self.tools.specs(), max_tokens,
    &mut |call| self.tools.exec(call, now_ms, &mut note),   // run one tool (code checks its inputs)
    &mut |step| show(step))?;                               // 🧮 / 🧠 / 🔎 lines live
let results = end.calls.iter().filter(|(_, o)| o.ok).map(..);   // what the tools really said
let (n, unknown) = unknown_numbers(&end.text, &results, &[text, &today]);
if !unknown.is_empty() {                                    // a number from nowhere
    let reply = send(check_message(&unknown))?;             // "these aren't in the results: fix or say OK"
    verdict = match fix_of(&reply.text) { Some(f) => "fixed" /* ✎ f */, None => "model_says_ok" };
}
emit(ToolCheck { numbers: n, unknown, verdict, .. });
```
- Only tools on the list run; arguments must be one JSON object (if not, the model is told and can fix them).
- The same call twice gets the earlier result back instead of running again.

**3. Safety.**
- **Passwords, secret keys and card numbers are never saved**; the model is told to tell you so, and the line on screen never shows the refused text.
- **Undo** moves a remembered fact to memory's trash; nothing is erased.
- The maths helper runs as a separate process with `-I` (isolated Python), a safe reader (no code runs), and a 40 s cut-off; a stuck helper is stopped.
- Nothing is sent off the laptop by these tools.
- *Bug found by the 10,000 generator and fixed:* when memory is full (5,000 facts) the tool said "disk problem". It now says "memory is full" to you and to the model.
- *Tests:* 3 pretend-engine chat tests using the **real** SymPy helper and the real memory store (right answer → ✓; wrong number 16 → told → ✎ corrected; model insists → ⚠; refused input; password refused; same fact once; Arabic recall; Undo → trash). Number-check generator 2,500 every run + 10,000 + 10,000 held-out; memory-call generator the same (half HARD: Arabic digits, separators, direction marks, emoji, doubled spaces): **45,000/45,000**. Screen lines 22,500 in both languages. 2/2 mutations caught. Screenshots EN/AR, light/dark, 1280/390.
- *Not measured yet (honest):* how often the real models call the right tool, and how long it takes, needs the PX13.
- *Update (Ali's "Yes", 2026-12-05): the answer is held until it is checked.* Text written **before** a tool runs streams as usual; text written **after** a tool ran is held ("Checking the numbers before showing the answer…"). If a number isn't in the tools' results, the AI rewrites the **whole** answer and only the rewrite is shown (✎ line), so Ali never sees the wrong number. A rewrite that is still wrong is shown with ⚠. The chat test proves the wrong "16" is never sent to the screen. Cost: an answer that used a tool now appears all at once, after the check (one extra model reply only when a number is wrong).

**4. How it looks.** `docs/img/tools_maths_en_light.png`, `docs/img/tools_fixed_ar_dark.png`, `docs/img/tools_remember_en_light.png`, `docs/img/tools_phone_ar_dark.png`.
```
Ali: "حل x² − 25x + 150 = 0"
  → model: maths{op: solve, expr: "x^2 - 25x + 150 = 0"}
  → helper: x = 10 ; x = 15 (checked)      🧮 shown
  → model explains: "x = 10 و x = 16"       → code: 16 not in results ✗
  → model told → "تصحيح: x = 10 و x = 15"   ✎ shown
```

**5. Practice for Ali.** Find `TOOLS_NOTE` in `app/desktop/src-tauri/src/tool_box.rs`. It is the instruction that tells the model when to use each tool. Add one sentence: "Use `recall` before quoting any price." Then think: which test in `tests/tools_chat.rs` would show it changed nothing it shouldn't?

**6. New terms.**
- tool call / استدعاء أداة: the AI asking the app to run a tool for it.
- tool result / نتيجة الأداة: what the tool gave back, which the AI reads.
- loop / لفّة: ask → tool → read → ask again, until the answer is ready.
- sidecar / برنامج مساعد جنب التطبيق: a small separate program (here Python) the app talks to.
- verdict / الحكم: what code decided after checking (ok, fixed…).
- undo / تراجع: put back what was just done.

## Lesson 40 — The locked code box, like Claude's (صندوق الكود المقفول)

**1. What we built and why.**
*Analogy:* a lab with a glass wall. The engineer (the AI) can do any experiment inside: mix, measure, calculate. But the room has no door to the street (no internet), no window into your office (your files), a timer that switches the lights off after 10 seconds, and anything he makes stays on the bench until **you** say "take it out".
*Real explanation:* your picks were C-AI + C-U1–U4 + K-U5 (2026-12-05, "exactly like Claude").
- **C-AI:** the AI writes Python, calls the tool `run_code`, reads the output or the error, fixes its code and explains. Nobody writes the code by hand.
- **C-U1:** reading and maths code runs by itself, in a fresh folder: `main.py`, `in/` (read-only **copies** of files you named), `out/` (the only place it can write), with a 10-second limit, a 1 GB limit and 64 KB of output kept.
- **C-U2:** internet, or saving a file into your folder, asks **every time**: Allow once / Show code / No. A saved file goes to `Documents › Super App › Code results` and never replaces another ("rates (2).csv").
- **C-U3:** one line "💻 Ran code in the locked box: …" with **Show code + output**.
- **C-U4:** a failed run goes back to the AI with its error, up to 3 tries; then it must stop and say what went wrong.
- **K-U5:** a skill's Python scripts can be copied into the box and run there, nowhere else.
- **Two walls:**
  - **The operating system** (the real wall, `app/codebox`): on Windows an **AppContainer** (the same kind of box Microsoft Store apps live in: no network unless allowed, no access to your documents) inside a **Job Object** (one process only, memory limit, killed when time is up or the app closes). On Linux (the build server) bubblewrap.
  - **Inside Python** (`app/sidecar/codebox/runner.py`): an audit hook refuses starting programs, native code, network, and writing outside `out/`.

**2. The key code** (`code_tool.rs`, shortened)
```rust
if *failed >= MAX_TRIES { return err("3 tries failed: tell Ali what went wrong"); }   // C-U4
for f in files { if !named_by_ali(f, ali_texts) { return err("not a file Ali named"); } } // only his files
if internet && !ask(CodeAsk { why: "internet", .. }) { return err("Ali said No"); }     // C-U2
let o = self.cb.run(&code, &files, &Limits { network: internet, ..Limits::default() })?; // the locked box
if o.ok() && save && ask(CodeAsk { why: "save", files: made, .. }) {                     // C-U2 again
    for f in made { save_unique(&self.save_dir, &f, ..)?; }                               // never overwrite
}
self.cb.clean(&o);                                                                         // the run's folder goes
if !o.ok() { *failed += 1; }   // the AI gets the error and "n tries left"
```

**3. Safety.**
- **Your files:** the AI can copy in only a path that appears in **your own message**; copies are read-only; originals are never opened for writing.
- **Internet / saving:** only after your tap, every time; Stop counts as No.
- **The OS wall alone holds:** a test removes the Python wall and proves bubblewrap alone still blocks the internet, `/root`, `/etc/passwd`, `/home` and writing to `/usr`.
- **Tests:** 10 box tests (escapes: internet ×2, reading home/other folders, writing outside, deleting an input, `os.system`, `subprocess`, `fork`, `ctypes`, `_posixsubprocess`, killing the app, adding a hook then starting a program; limits: time, 3 GB memory, output flood, even straight to the file handle); generator **2,500 every run + 10,000 + 10,000 held-out = 22,500/22,500** (half real maths with exact answers, half escapes, with Arabic comments, emoji, blank lines). 7 chat tests (runs + number check, 3 tries then stop, internet asks, save asks + "(2)" + No keeps nothing, only files you named, skill scripts only from the skill in use, never `../`). Screen lines 22,500.
- *Found while testing:* adding a second audit hook is **not** a way out (Python never lets a new hook remove ours), so it is tested as "add a hook, then try to start a program" instead.
- **Not tested yet (honest):** the **Windows** wall has been compiled and checked for Windows here, but it has **not run on Windows yet**. It needs one run on your PX13 (or one Windows test run with your OK, because of the GitHub minutes). Until then, on Windows the box is built but unproven. Python itself must also be packed with the app for Windows (open item).

**4. How it looks.** `docs/img/code_ran_light.png` (line + Show code + output), `docs/img/code_ask_dark.png` (Save? card with the code shown), `docs/img/code_saved_light.png`.
```
AI: run_code{purpose, code}  →  box: fresh folder, no net, 10 s  →  output / error
       ↑ fix (max 3 tries) ←──────── error ─┘
save / internet  →  card: Allow once | Show code | No   (only your tap)
```

**5. Practice for Ali.** Ask the chat: "What is the average of 1200, 1350 and 980?" Open **Show code + output** and find the line that adds the numbers. Then ask: "Make the rate table and save it", tap **Show code**, and find where it writes `out/rates.csv` before you tap Allow once.

**6. New terms.**
- sandbox / صندوق مقفول: a place where a program runs without reaching the rest of the computer.
- AppContainer / حاوية تطبيق: Windows' own sandbox for apps.
- Job Object / مهمة ويندوز: Windows' way to limit time, memory and child programs for a group of processes.
- audit hook / مراقب داخلي: Python code that is told before risky actions and can refuse them.
- read-only copy / نسخة للقراءة بس: a copy that can be read but not changed.
- timeout / مهلة: the most time allowed before it is stopped.

## Lesson 41 — Maths you can check: steps, Edit and the maths panel (الرياضة اللي تقدر تراجعها)

**1. What we built and why.**
*Analogy:* a good teacher doesn't just say "the answer is 10". She says what she understood, writes each step on the board, and ticks each step after checking it. If she copied the question wrong, you can say "no, it's 144, not 150" before she goes on.
*Real explanation:* you approved X-U1 to X-U4 ("build what u recommend", 2026-12-05).
- **X-U1:** every maths answer starts with "💡 I understood: x² − 25x + 150 = 0 · Edit". Edit opens the maths panel with that equation in it.
- **X-U2:** "Exact · ✓ checked (put back → 0)" says *how* code checked the answer. **Show steps (5)** opens teacher steps. Each step has its own ✓, and each ✓ is a real check by code (expand the factors back, put each answer back, divide with remainder 0, differentiate back, a second method). A step that fails shows a coral "⚠ not confirmed", never a ✓.
- **X-U3:** the **maths panel** (🧮 next to Send, or "Open in maths panel"). It has buttons for Solve, d/dx, ∫, lim, Simplify, Factor, Expand, det, inverse, plus √ ^ π ∞. It is solved by code on the laptop (SymPy), with no AI and nothing sent. "Ask the AI about this" puts the question in the chat box; you press Send yourself.
- **X-U4:** no exact formula → "Approximate: this one has no exact formula; 1 real answer, 4 complex" in coral. A very long exact formula is shown as decimals marked ≈.
- **The rule (AI1):** the AI still explains in its own words. Code makes the numbers and the ✓ marks.

**2. The key code** (`app/sidecar/maths/solver.py`, the "each factor" step):
```python
f = sp.factor(e)                                   # (x - 15)*(x - 10)
steps.append(_step("factor", f"{show(f)} = 0",
                   _zero(sp.expand(f) - e)))       # ✓ only if multiplying back gives the equation
bases = [a.base if isinstance(a, sp.Pow) else a for a in factors]
steps.append(_step("each_factor", " or ".join(f"{show(b)} = 0" for b in bases),
                   all(sp.rem(sp.Poly(e, x), sp.Poly(b, x)).is_zero for b in bases)))
                                                   # ✓ only if each factor divides it, remainder 0
```
- `_step(say, math, ok)`: `say` is a code word that the screen turns into an English sentence. `ok` is never just set to `True`: every step has its own check.
- `sp.rem(...)`: the remainder of a polynomial division. 0 means the factor really is part of the equation. The 10,000 test found a case where the old check (solving each factor exactly) couldn't confirm a degree-4 factor, so it now uses this exact, fast check.

**3. Safety.**
- **A wrong ✓ would be a lie.** Mutation tests plant a wrong factor, a wrong answer, a wrong derivative, a wrong area and a wrong determinant. Each one loses its ✓.
- **A step can never hide the answer.** If building the steps fails, the answer still shows, just without steps.
- **The panel sends nothing.** It runs the same safe reader as before (only maths words, a 10-second limit, a separate process). "Ask the AI" only fills the box; it never sends.
- **What you see is what was used.** A restating step ("The function: x³ + sin(x)") gets its ✓ only if the printed maths reads back as the same expression.

**4. How it looks.** `docs/img/maths_steps_light.png` / `_dark` (card + 5 steps), `maths_panel_light.png` / `_dark` (Edit → 144 → x = 9, x = 16), `maths_approx_*` (coral), `maths_phone_*` (the panel as a bottom sheet on a phone).

**5. Practice task.** In the panel, pick **lim**, type `(x^2-4)/(x-2)` with point `2`, and press Solve. Open the steps. Which step says straight substitution gives no value? What does the "Simplify first" step turn the expression into? (Answer: `x + 2`, so the limit is 4.)

**6. New terms.**
| English | Egyptian Arabic | Meaning |
|---|---|---|
| step check | مراجعة الخطوة | code proves one step on its own |
| factor | عامل / تحليل | a piece you multiply: (x − 10) |
| remainder | الباقي | what is left after dividing; 0 = divides exactly |
| mutation test | اختبار التخريب | plant a mistake on purpose; the test must catch it |
| bottom sheet | لوحة من تحت | a panel that slides up from the bottom on a phone |
| approximate | تقريبي | a decimal close to the true answer, not exact |

## Lesson 42 — Files like Claude: the AI writes, code builds and checks (ملفات وورد وإكسل وباوربوينت)

**1. What we built and why.**
*Analogy:* an engineer dictates a quotation to a careful secretary. The engineer decides what goes in: the cranes, days, rates and wording. The secretary types it on the company letterhead, works every total out again with a calculator, and, for anything about money, shows the boss the numbers before printing. She also never throws away an old copy; the new one gets "(2)".
*Real explanation:* you approved F-AI + F-U1–U4 (2026-12-05).
- **F-AI:** the AI calls the tool `make_file` with a *spec*: the type (docx, xlsx, pptx, pdf), the name, and the content (sheets with rows and Excel formulas, or headings/paragraphs/tables, or slides). Code (`app/sidecar/files/maker.py`) builds the real file.
- **F-U2:** every formula is worked out again by **our own checker** (`formulas.py`), with exact fractions and Excel's own rules. A formula that fails goes back to the AI with the reason, and it fixes it (3 tries). The card says "5 formulas · ✓ all checked", or which ones couldn't be checked.
- **F-U3:** a money file (quote, invoice, prices, or any file with KWD/EGP/$… in it) shows **code's numbers first**: "Money document → check the numbers first", with LTM 1100 6,000 … Total 9,834.23, then **Looks right, make it / Edit**. Nothing is saved before your tap.
- **F-U4:** saved in **Documents › Super App**. It never replaces a file: the second copy is "Quote Al-Sayer (2).xlsx".
- **F-U1:** a file card with **Open** and **Folder**. Arabic files are right-to-left in Word, Excel and PowerPoint. Company templates in **Documents › Super App › Templates** are used when the AI names one (your letterhead stays).
- **Not yet:** Arabic in a **PDF** (it needs letter shaping); the app says so and offers Word instead. Your choice is waiting (see the chat).

**2. The key code** (`formulas.py`, how one formula is worked out):
```python
def value(self, sheet, row, col, depth=0):
    raw = self.sheets[sheet].get((row, col))
    if not is_formula(raw):                 # a plain number or text: just return it
        return Fraction(str(raw)) if isinstance(raw, (int, float)) else raw
    if key in self.busy:                    # D9 = D9 + 1 would never end
        raise FormulaError("#CIRCULAR!")
    self.busy.add(key)
    v = self.eval(parse(raw), sheet, depth + 1)  # parse into a tree first: never run as code
    self.cache[key] = v                     # each cell is worked out once
    return v
```
- `Fraction`: 0.1 + 0.2 is exactly 0.3, so money never drifts by a fils.
- `parse(...)`: the formula becomes a tree of numbers, cells and operations. Nothing in it can run as a program.
- `#CIRCULAR!`: a cell that depends on itself is caught instead of looping forever.

**3. Safety.**
- **The spec is data, not code.** Names are cleaned (`../../etc/passwd` becomes `passwd.pdf` inside the folder). A template can only be a plain name inside your Templates folder.
- **Money:** code's numbers are shown before saving. A wrong number in the AI's own words is caught by the number check (tested: 9,843.23 vs 9,834.23 → the AI rewrites it before you see it).
- **Never overwrite:** a new name every time, checked at the moment of writing.
- **Open / Folder** only works for files the app saved in Documents › Super App; anything else is refused.
- **Licences:** only MIT/BSD libraries. The formula libraries on GitHub are GPL/EUPL, so the checker is our own.

**4. How it looks.** `docs/img/files_money_*` (the money check), `files_card_*` (the file card), `files_word_*` (Arabic Word on the letterhead), `files_phone_*`.

**5. Practice task.** In Excel, a cell says `=ROUND(D4*0.15,2)` and D4 is 8,551.50. Work it out by hand: 8,551.50 × 0.15 = 1,282.725. Excel rounds half away from zero, so what does the cell show? (1,282.73.) Now try −2.5 rounded to 0 digits. (−3, not −2.)

**6. New terms.**
| English | Egyptian Arabic | Meaning |
|---|---|---|
| spec | المواصفات | the plan of the file that the AI writes; code builds from it |
| formula | معادلة | `=B2*C2` in Excel |
| circular reference | مرجع دائري | a cell that needs itself to be worked out |
| template | قالب | your company's file with the letterhead and styles |
| right-to-left (RTL) | من اليمين للشمال | how Arabic pages run |
| letter shaping | تشكيل الحروف | joining Arabic letters (ب → بـ) so a PDF shows them right |

## Lesson 43 — Memory you control: the Memory screen, prices ask first, "forget" asks (الذاكرة اللي إنت متحكم فيها)

**1. What we built and why.**
*Analogy:* a good office assistant keeps a notebook about your clients. Small things ("Al-Sayer pays after 30 days") they just write down, and tell you. A **price**, which will end up in a quotation, they read back to you first: "Write this down: LTM 1100, Kuwait, 1,200 KWD?" When you say "forget everything about Al-Sayer", they show you the pages first and tear them out only when you say yes, and they keep them in a drawer in case you change your mind. Passwords never go in the notebook.
*Real explanation:* you approved M-U1–M-U5 (2026-12-05).
- **M-U1:** small facts are saved by the AI with `remember`, with a line "🧠 Remembered … · Undo". This was built before.
- **M-U2:** if the fact has **a number and a currency** (KWD, EGP, $, دينار, جنيه …), code stops and shows you the card "A price: remember it?" with **Remember / No**. **No** means it is not saved, and the AI is told so.
- **M-U3:** **Memory** in the sidebar. It shows every fact, grouped (Prices, Clients, Companies, People, Preferences, Other), with:
  - **search**;
  - **+ Add** (what you type yourself is saved without the price question: you are the one deciding);
  - **Edit**, and **Delete** (to the trash, with **Undo**);
  - a **Trash** with Put back, and "Empty the trash", which asks first.
- **M-U4:** a new tool, `forget`. Code finds the matching facts (any Arabic spelling) and shows the list: "Forget these 2 facts about Al-Sayer?" with **Forget them / Keep**. Nothing is deleted before your tap, and even then the facts only go to the trash (Undo on the line).
- **M-U5:** passwords, codes, keys and card numbers are never saved. They are refused *before* any question, so you are never asked "remember your password?".

**2. The key code** (`src-tauri/src/tool_box.rs`, `exec_asking`, the price question, a little simplified):
```rust
"remember" => {
    let fresh = !text.is_empty() && GROUPS.contains(&group.as_str())   // a real, storable fact
        && secret_kind(&text).is_none()                                // never ask about a password
        && !already_saved(&text);                                      // the same fact: no question
    if fresh && is_price(&text) && !ask(price_card(&text)) {           // a price: wait for Ali's tap
        note.output = "price_no";                                      // the line says "you tapped No"
        return ToolOut::err("Ali tapped No: this price was NOT remembered.");
    }
    self.exec(c, now_ms, note)                                         // otherwise: the normal safe save
}
```
- `secret_kind`: passwords, keys and card numbers (the bank-card check is the Luhn sum) are caught first.
- `is_price`: a number **and** a currency in the same fact; "120 tons" or "30 days" is not a price.
- `ask(...)`: the same waiting channel as the code box and the money file: the chat stops until you tap.

**3. Safety.**
- **Data:** everything stays in one file on this laptop (`memory.json`), written safely (temp file → rename, the previous copy kept as `.bak`).
- **Nothing is lost by one tap:** Delete and Forget go to the trash, and only "Empty the trash" deletes for good, after its own question.
- **An empty "forget"** is refused. "Forget everything" at once is only possible on the Memory screen, where you see the list.
- **Your words are kept as typed:** the card shows the fact exactly as it will be saved (tested on 2,500 random facts).
- **Money:** a price only becomes "known" after your yes, so a quote can't use a rate you never confirmed.

**4. How it looks.**
- `docs/img/memory_screen_*`: the Memory screen, as on the approved M1 page.
- `memory_price_*`: the price question in the chat.
- `memory_forget_*`: the forget list.
- `memory_edit_*`, `memory_trash_*`, `memory_phone_*`, `memory_chat_phone_*`.

**5. Practice task.** Which of these would ask "A price: remember it?" and which would just be saved?
- (a) "Grove GMK day rate 850.5 KWD"
- (b) "Hassan works 6 days a week"
- (c) "PIN 4321"
- (d) "حسن بياخد ٣٠٠٠ جنيه"

Answers: (a) and (d) ask, because each has a number and a currency. (b) is just saved: 6 days is not money. (c) is refused and never saved.

**6. New terms.**
| English | Egyptian Arabic | Meaning |
|---|---|---|
| fact | معلومة | one thing the app remembers |
| trash | سلة المحذوفات | where deleted facts wait, so Undo can bring them back |
| undo | تراجع | put back what was just deleted |
| confirmation | تأكيد | the question before something important happens |
| query | كلمات البحث | the words used to find facts |

## Lesson 44 — Backups you can trust (نسخ احتياطية تقدر تعتمد عليها)

**1. What we built and why.**
*Analogy:* every morning a careful clerk photocopies the important files (chats, memory, settings, skills, your templates) into a sealed, dated envelope, with a list of every page and its fingerprint. Before putting an old envelope back, the clerk checks every page against its fingerprint. Before swapping, the clerk photocopies today's files too, so the swap can be undone.
*Real explanation:* `backup_store.rs` is the engine under the Backups card. What the card looks like waits for your pick (A1–A4 on the Phase 1 options page). The engine:
- makes one `.zip` per backup in **Documents › Super App › Backups**;
- includes only your own data, never the models (tens of GB, downloaded again), the web cache or the logs;
- never replaces an old backup;
- puts a list of every file with its **SHA-256 fingerprint** inside each backup.

**2. The key code** (checking a backup before restoring, a little simplified):
```rust
for (name, bytes) in &files {
    if target(name).is_none() { return Err(Unsafe(name)) }        // only chats/, memory/ … templates/
    let e = manifest.files.iter().find(|e| &e.path == name)       // every file must be on the list
        .ok_or(Damaged("not in manifest"))?;
    if e.sha256 != hex(&Sha256::digest(bytes)) {                  // and match its fingerprint
        return Err(Damaged(format!("changed: {name}")));
    }
}
let before = self.make("before_restore", now, label)?;           // back up NOW before changing anything
```
- `target(...)`: refuses `../` and absolute paths, so a bad zip can't write outside the app's folders.
- `Sha256::digest`: one changed byte gives a completely different fingerprint.
- `make("before_restore")`: the restore itself can be undone.

**3. Safety.**
- A damaged or tampered backup is refused **before** anything changes (tested by flipping bytes inside a zip).
- A half-written backup is never listed: it is written as `.tmp`, then renamed.
- The parts that a restore replaces are kept in `.restore_old` until the next restore.
- Old backups are only *chosen* for deletion (14 daily + 8 weekly). Nothing is deleted until you pick the rule.

**4. How it looks.** Not on screen yet. The Backups card is option A4 on the Phase 1 options page (https://claude.ai/artifact/WWnf7HuSRkmaGvgA4cx87X).

**5. Practice task.** You restore the backup of 4 Dec, then notice you needed a fact you added on 5 Dec. Where is it? (In the "before_restore" backup the app made just before. Restore that one to undo.)

**6. New terms.**
| English | Egyptian Arabic | Meaning |
|---|---|---|
| backup | نسخة احتياطية | a saved copy to go back to |
| restore | استرجاع | putting a backup back |
| fingerprint (SHA-256 hash) | بصمة الملف | a short code that changes if one byte changes |
| manifest | قايمة المحتويات | the list of files inside the backup |
| retention | مدة الاحتفاظ | how many old backups are kept |

## Lesson 45 — "What happened" and backups every morning (سجل "إيه اللي حصل" ونسخة احتياطية كل صبح)

**1. What we built and why.**
*Analogy:* a site office keeps a daily logbook (دفتر يومية): every crane that went out, every quote sent, every price written down, with the time. At 09:15 the clerk photocopies the important files into a dated envelope. If the boss asks "who changed this price?", he opens the logbook; if a file is ruined, he opens yesterday's envelope.
*Real explanation:* this is what you approved (A-U1–U5):
- `activity_store.rs` writes one line per thing the app did, into one file per month (`data/activity/2026-12.jsonl`). Lines older than 12 months are deleted automatically.
- `from_note` is the **one shared place** that turns a tool's result (file made, fact remembered, facts forgotten, file saved by code) into a log line. The chat also writes a line when a model loads and when it looks something up on the internet.
- `backup_desk.rs` makes a backup at 09:15 every day (or the first time the laptop is on after 09:15) and before every screen update. It keeps 14 days + 8 weeks and deletes the older ones by itself, and it logs each backup.
- "What happened" in the sidebar shows it all newest first, by day, with the chips All / Files / Memory / Money / Internet / Models / Backups, search, and Open / Undo / Put back. The Backups card has "Back up now" and "Restore…" (asks first).

**2. The key code** (the daily rule, `backup_desk.rs`, and the screen's buttons, `actText.ts`):
```rust
pub const DAILY_AT: &str = "0915";                       // Ali's time (A-U3)
pub fn daily_due(now: (&str, &str), last: Option<&str>) -> bool {
    now.1 >= DAILY_AT && last != Some(now.0)             // after 09:15, and none made today yet
}
```
```ts
export function actAction(e: ActEvent) {
  if (e.path) return "open";                                  // a saved file → Open
  if (e.what === "remembered" && e.ids?.length) return "undo"; // a new fact → Undo (to the trash)
  if (e.what === "forgot" && e.ids?.length) return "putback";  // forgotten facts → Put back
  return null;                                                // nothing to undo (e.g. a backup)
}
```
- `now` is the laptop's **local** time (the `jiff` library, MIT), so 09:15 is Cairo's 09:15, not London's.
- `last != Some(today)`: a laptop that was asleep at 09:15 still backs up when it wakes, once.

**3. Safety.**
- Everything stays on the laptop: the log in the app's folder, backups in Documents › Super App › Backups. Nothing is sent.
- If the backup before an update fails, the update is **refused** ("backup_failed"), so an update can never happen without a way back.
- Restore asks first and backs up today before changing anything. Correction of the mock-up's wording: restoring **replaces** memory with the old backup's memory; today's facts are not lost, they are in the "before restore" backup, and the screen says so.
- A damaged log line is skipped, not a crash. Automatic deletion only touches backups older than the rule and log months older than 12.

**4. How it looks.** `docs/img/activity_light.png`, `activity_dark.png`, `activity_memory_light.png` (Memory chip), `activity_restore_light.png` (the Restore ask), `activity_phone_dark.png` (phone width).

**5. Practice task.** The laptop was closed from Thursday 18:00 to Saturday 11:00. How many daily backups are made, and when? (One, on Saturday soon after 11:00, at the first check once the laptop and the app are on again; the check runs every 5 minutes. Friday has none because the laptop was off.)

**6. New terms.**
| English | Egyptian Arabic | Meaning |
|---|---|---|
| activity log | سجل الأحداث | a list of everything the app did, with the time |
| timer / background thread | مؤقت / خيط شغال في الخلفية | code that wakes up every few minutes by itself |
| local time | التوقيت المحلي | the laptop's own clock and time zone |
| filter chip | زرار فلتر | a small button that shows only one kind of line |
| retention | مدة الاحتفاظ | how long old things are kept before deletion |

## Lesson 46 — Documents like Claude: print, then look at every page (مستندات زي Claude: اطبع، وبص على كل صفحة)

**1. What we built and why.**
*Analogy:* a careful secretary types a letter, prints it, then **holds the printed page up and reads it** before handing it to the boss: is every number there? Did the table fall off the edge of the paper? Is there a blank page? If something is wrong, she fixes it and prints again. The boss only ever sees the good copy.
*Real explanation:* you ticked PDF-U1, PDF-U2 and DOC-U1–U3:
- The AI writes and designs the document. `pdf_html.py` turns it into one web page: headings, tables, Arabic right to left, your gold heading colour, IBM Plex fonts.
- The **browser engine** prints that page to PDF. On Windows that's Microsoft Edge's engine, the same one inside the app's window (WebView2). It joins Arabic letters properly, so Arabic PDFs work now.
- `pages.py` reads the PDF back **like Claude does**: it rebuilds every line from where each letter sits on the page, checks that every word and number the AI wrote is there, that nothing touches the paper's edge, and that no page is empty. It also makes a small picture of each page for the file card.
- If a check fails, the problems go back to the AI (up to 3 tries). The card then says "✎ Fixed before showing you: …".

**2. The key code** (`pages.py`, the number rule, simplified):
```python
nums = set()
for line in found_lines:                 # lines rebuilt from letter positions
    nums.update(NUM.findall(norm(line)))  # every whole number on the page: "1,200", "6,350.000"
for word, shown in tokens(expected):      # every word the AI wrote
    if NUM.fullmatch(norm(shown)):
        if norm(shown) not in nums:       # a number must be there whole and exact:
            missing.append(shown)         # "100.00" is NOT found inside "2,100.00"
```
- `norm` turns Eastern digits (٦) into 6 and removes invisible direction marks, so "٣٠ يوم" and "30" match.
- That rule came from the generator: in the first 10,000-case run, 20 removed numbers were "found" inside other numbers. Now they're caught.
- The generator taught four more rules, each a real bug fixed in `pages.py`:
  1. PDF readers return Arabic pieces out of order, so lines are rebuilt from where each letter sits (its baseline).
  2. Words are compared **whole, line by line**: reading backwards across two lines once glued "Date" + "invoice" into a fake "Dec".
  3. Letter gaps are measured with each letter's full width; a letter that never joins (ا د ر و) can still leave a small gap, so two neighbouring pieces may form one word.
  4. Where Arabic meets English or digits with no gap, the line is split there too.

**3. Safety.**
- The AI's text is **escaped**: it can never become web code. The page may load only the app's own fonts (a Content-Security-Policy), nothing from the internet.
- The browser runs with a throw-away profile that is deleted after printing, and is stopped after 40 s.
- A real bug found while building: a number format like `#,##0.000` (3 decimals, as Kuwaiti dinars use) printed only 2 decimals in Word/PDF/PowerPoint tables. It was fixed in the one shared place (`display`), so all three formats are right now.
- The card never says ✓ when a problem is left: after 3 tries it shows the problems in coral.

**4. How it looks.** `docs/img/pdf_card_light.png`, `pdf_card_dark.png`, `pdf_card_phone_light.png`, `pdf_card_phone_dark.png`: the real page picture, "✓ Page looked at…" and "✎ Fixed before showing you…".

**5. Practice task.** The AI makes a fleet table with 20 columns of prices in one PDF. What will the checker report, and what should the AI do on try 2? (The columns past the paper's edge come back as missing. The AI splits the table into two narrower tables, or turns the page into fewer columns.)

**6. New terms.**
| English | Egyptian Arabic | Meaning |
|---|---|---|
| render / rendering engine | محرك العرض | the part of a browser that draws a page |
| print to PDF | طباعة PDF | saving a page as a PDF instead of on paper |
| baseline | خط السطر | the invisible line letters sit on |
| escape (text) | تأمين النص | making text safe so it can't act as code |
| false alarm | إنذار كاذب | a check that complains when nothing is wrong |

## Lesson 47 — Slides with a designer and an art director (شرائح ليها مصمم ومدير فني)

**1. What we built and why.**
*Analogy:* a print shop has two people. The **designer** gets your words and lays them out: picks the colours, a big number here, a chart there, a crane drawing on the cover. Then the **art director** holds every finished sheet up to the light with a ruler: does the text fit? Can you read it on that colour? Are two pages in a row the same? Is every number from your quote still there? If a sheet fails, it goes back to the designer. You only see sheets that passed.
*Real explanation:* you said OK to DS1–DS6 and DS-M. This part builds the designer and the art director for PowerPoint:
- `design.py` (the designer). The AI writes a **design brief**: theme, mood, 3 colours, 2 fonts, a motif (boom, hook, tower) and the order of layouts. Code then draws each slide from a **layout library** (title, big number, chart, process, three facts, comparison, table, closing). Charts are real, editable PowerPoint charts made from the numbers. Icons are Lucide (ISC licence); the crane drawings were made for the app.
- `design_check.py` (the art director). It reads the **saved file** back and scores it out of 100: fit 25, words 15, contrast 15, fonts 10, margins 10, variety 10, visuals 15. A deck goes back to the AI if it scores under 85 **or** has a "hard" problem: a missing word or number, wrong chart numbers, text overlapping, text that doesn't fit, unreadable colours, too many items, or more than 40 words on a slide. All of this happens within the same 3 tries.
- The file card shows the score and a **Design** fold with the brief (colours as swatches, fonts, motif, layouts).

**2. The key code** (`design_check.py`, the score, simplified):
```python
WEIGHTS = {"fit": 25, "words": 15, "contrast": 15, "fonts": 10,
           "margins": 10, "variety": 10, "visuals": 15}
share = {k: sum(ok) / n for k, ok in per.items()}   # share of slides that passed each check
share["visuals"] = min(1.0, share["visuals"] / 0.5)  # half the slides with a visual is enough
score = round(sum(WEIGHTS[k] * share[k] for k in WEIGHTS))
hard = [p for p in problems if p["what"] in HARD]    # a reader would see these at once
ok = score >= 85 and not hard                        # else: back to the AI with the list
```
- `per[k]` holds one True/False per slide, so 1 bad slide in 10 costs a tenth of that check's points.
- `HARD` problems fail the deck even at a score of 98. The 10,000-case run showed why: a slide of 60 words still scored 96.

**3. Safety.**
- The checker reads the **file itself**, not the AI's plan. What it scores is what you will open.
- Every word and number the AI wrote must be in the file, and every chart must hold exactly the AI's numbers. Code compares them, so a chart can't quietly show a wrong price.
- Brand colours that are hard to read are never used for text. Code picks black or white ink (contrast 7:1 or more) and says so in the brief ("changed").
- A list longer than a layout holds is **reported** (`too_many`), never cut without saying.
- The logo is read only from the app's brand folder, only png/jpg up to 5 MB, and checked to be a real picture.

**4. How it looks.** `docs/img/deck_nile_slides.png` and `deck_steel_arabic_slides.png` show whole decks (both 100/100). `deck_arabic_sum_and_closing.png` shows the Arabic sum and the new closing slide. `deck_card_light.png`, `deck_card_dark.png`, `deck_card_phone_light.png` and `deck_card_phone_dark.png` show the file card.
```
AI brief → design.py draws → saved .pptx → design_check.py reads it → score ≥ 85 and no hard problem?
                                                                         no → back to the AI (try 2, 3)
                                                                         yes → file card: score + Design fold
```

**5. What the 10,000 test decks taught us** (before → after):
- **A 2-slide deck, title then closing, "looked the same twice".** The closing layout really was a copy of the title layout, so the checker was right. Fix: the closing slide got its own look, a tall accent bar beside the words.
- **A slide with 41–80 words passed with a score of 92–98.** Fix: more than 40 words is now a hard problem.
- **Arabic sums.** We tried to force "1,200.000 × 5 أيام = 6,000.000" to read left to right. PowerPoint and LibreOffice disagreed, and the hidden marks garbled it. Fix: on Arabic slides, sums are written the normal Arabic way, right to left like school maths. Both programs read that the same way. The old code is kept in `archive/rtl_sum_ltr/`.
- **Results:** 10,000 decks: 10 wrong → 0 wrong. A held-out 2,500 on new seeds, run only after the fixes: 8 wrong → 0 wrong (the first held-out run, seeds 3,000,001+, also had the two bugs; the new one, seeds 4,000,001+, was never looked at before). Clean decks average 99.7, lowest 85.

**6. Practice task.** You ask for a 6-slide deck. The AI makes slides 3 and 4 both "three facts". What does the checker report, how many points does the deck lose, and does it go back to the AI? (It reports `same_layout` on slide 4. Variety loses 1/6 of its 10 points, about 2. That is not hard, so if everything else passes the score is about 98 and the deck is shown, with "same layout" listed on the card.)

**7. New terms.**
| English | Egyptian Arabic | Meaning |
|---|---|---|
| design brief | ملخص التصميم | the short plan: mood, colours, fonts, motif, layout order |
| layout | تخطيط الشريحة | where the title, number, chart and pictures sit |
| contrast ratio | نسبة التباين | how much darker the text is than what's behind it (4.5 : 1 or more) |
| motif | عنصر متكرر / موتيف | one picture idea repeated through the deck (hook, boom) |
| hard problem | مشكلة لازم تتصلح | a mistake that always sends the file back, whatever the score |
| right-to-left (RTL) | من اليمين للشمال | the direction Arabic lines are read |

## Lesson 48 — Assistants and the brand kit: the same look for the same kind of work (مساعدين وهوية الشركة: نفس الشكل لنفس نوع الشغل)

**1. What we built and why.**
*Everyday analogy:* in a print shop, each regular customer has a folder: their colours, their logo and how they like things written. When that customer walks in, the worker opens their folder first and doesn't ask again. An **assistant** is that folder for a kind of work (Crane quotes · Gulf clients, Fleet decks). The **brand kit** is your company's stamp, used in every file.
*Real explanation:*
- **The Assistants screen (DS2a):** each assistant has a **look** (Nile gold, Site steel, Blueprint, Desert, Plain, or Your brand colours), how it **answers** (e.g. "Formal Arabic, KWD with 3 decimals") and the words it is **used when** (quote, عرض سعر, Kuwait). The brand kit (logo, company names in English and Arabic, contact line, 4 colours, 2 fonts) is saved once.
- **In chat (DS2b):** you can also just say "When I make quotes for Gulf clients, use Nile gold and formal Arabic". The AI fills a **Save this as an assistant?** card. Code checks every field first. You tap **Save**, **Change** or **Not now**. A save goes to "What happened" with **Undo**.
- **Picking (DS2c):** code, not the AI, reads your message and picks the assistant whose words fit best. The chat shows **Using: Crane quotes · Gulf clients · Change**. If two fit equally, it asks you which one before answering. The look you picked is **forced** onto the PowerPoint: code overrides the AI's theme.

**2. The key code** (`src-tauri/src/assistants_store.rs`, the picker):
```rust
pub fn pick(list: &[Assistant], message: &str) -> Pick {
    let mw = words(message);                      // cleaned words: Arabic folded, "ال" removed, plural → singular
    let mut scored: Vec<(usize, &Assistant)> = list.iter()
        .filter(|a| a.on)                         // a switched-off assistant is never picked
        .map(|a| (fit(a, &mw), a))                // fit = how many of your words its phrases cover
        .filter(|s| s.0 > 0).collect();
    scored.sort_by_key(|b| std::cmp::Reverse(b.0)); // best first
    match scored.as_slice() {
        [] => Pick::None,                          // nothing fits → no assistant, the AI designs
        [best, rest @ ..] if rest.first().is_none_or(|r| r.0 < best.0)
            => Pick::One(best.1.id.clone()),       // one clear winner → "Using: …"
        [best, ..] => Pick::Ask(scored.iter().take_while(|s| s.0 == best.0) // a tie → ask Ali
            .take(3).map(|s| s.1.id.clone()).collect()),                 // (up to 3 choices)
    }
}
```

**3. Safety.**
- **Nothing is saved without your tap.** The AI only drafts the card; Save, Change and Not now are yours.
- **Code checks every field** before the card shows (name, look, answer length, at most 20 words). A field that looks like a password or key is refused (`secret:…`), the same check memory uses.
- **Two assistants can't have the same name.** Otherwise the app would keep asking "which one?" forever. Rust refuses `exists` on add, change and put-back.
- **Delete asks first, then offers Undo.** Deleted assistants go to a trash folder, never straight out.
- **The logo:** only PNG/JPEG up to 5 MB, checked from its bytes, not its file name. The old logo is kept as `logo-old.*`.
- Files are written to a `.new` copy first, then swapped in, so a power cut can't leave half a file.
- Everything stays on the laptop (`<data>/assistants/`, `<data>/brand/`).

**4. How it looks.** `docs/img/assistants_light.png`, `assistants_dark.png` and `assistants_*_390.png` (phone) show the screen. `assistant_card_light/dark.png` shows the Save card. `assistant_using_light/dark.png` shows the "Using:" chip with Change, `assistant_which_light/dark.png` the "which one?" question, and `assistant_chat_phone_light/dark.png` the whole flow on a phone.
```
your message → words() → fit for each assistant (on only)
     ├─ none fits → the AI designs freely
     ├─ one best  → "Using: X · Change" → X's look forced into the file, X's answer style given to the AI
     └─ a tie     → "Which assistant?" → your tap → same as above
```

**5. What the tests taught us** (before → after):
- **"theses" didn't match "thesis".** Fixed by our own small plural → singular step. A test keeps "these" ≠ "thesis". (The same run also showed a generator bug that wrote "thesiss"; that was fixed in the generator, said openly.)
- **The score counted nested phrases twice** ("quote" inside "Gulf quote"). Now it counts your message's words covered, once each.
- **"Quotes" and "quote" were both kept** as separate words. Now duplicates are found by their singular form.
- **The preview** (screenshots outside the app) took your assistant sentence for a money question. Checked: the real Rust money reader returns nothing for both messages, so the bug was only in the preview. Fixed there.
- **Light mode:** the Change menu's text was nearly invisible (it reused the dark sidebar's pale text). It now has its own colours in both modes.
- **Results:** 10,000 cases (seed 1): 0 wrong. Another 10,000 (seed 20,001): 0 wrong. Held-out 2,500 (seed 9,000,001, run only after the fixes): 0 wrong. 138 of 144 shapes seen (96 %, HARD mode included: Eastern digits, joined و/ب/ل, direction marks, mixed Arabic/English). Chat tests: 5/5, including "the look reaches the PowerPoint".

**6. Practice task.** You have two assistants: "Crane quotes" (used when: quote, Kuwait) and "Fleet decks" (used when: fleet, PowerPoint). You type "Make a PowerPoint quote". What does the app do? (Both fit one word each, so it's a tie: it asks "Which assistant?" with both, and waits for your tap.) And for "Kuwait quote in PowerPoint"? (Crane quotes covers 2 words and Fleet decks covers 1, so it uses Crane quotes without asking.)

**7. New terms.**
| English | Egyptian Arabic | Meaning |
|---|---|---|
| assistant | مساعد | a saved look + answer style for one kind of work |
| brand kit | هوية الشركة | logo, names, colours and fonts used in every file |
| match / fit | تطابق | how many of your words an assistant's words cover |
| tie | تعادل | two assistants fit the same, so the app asks you |
| trash | سلة المحذوفات | where deleted things wait, so Undo can bring them back |
| atomic write | كتابة آمنة مرة واحدة | write a new copy, then swap, so a file is never half-written |

## Lesson 49 — Three looks before the deck: see it first, then choose (٣ أشكال قبل العرض: شوف الأول وبعدين اختار)

**1. What we built and why.**
*Everyday analogy:* before painting a whole villa, a painter paints three small squares on one wall: gold, steel grey, blue. You look, point at one (or say "this colour with that trim"), and only then does he paint the whole villa.
*Real explanation:*
- **The 3 looks (DS3/DS3b):** before every designed PowerPoint, the app makes **only the first slide**, in three looks, and shows them as pictures. **Use this** makes the full deck in that look. **3 more** shows three new looks, never one you already saw. **Mix** takes the colours of one look and the style of another (stripe, grid, crane drawing, heading font). It shows the mixed slide first, before anything is made.
- **The assistant's look comes first (DS3b):** if an assistant fits your message (Lesson 48), its look is look 1, ready with one tap. If the AI chose its own colours, those are look 1.
- **What you see is what you get:** the picture is drawn from the **real saved .pptx** (`slide_svg.py` reads every shape, text, picture, table and chart back from the file), not from the AI's plan. The same pictures now appear on the file card (the first 4 slides).
- **Decided in one place:** `design.looks_for()` picks the looks, and `design.apply_look()` turns your pick into the brief. Both the picture and the final deck use it. Rust only accepts an answer that matches what was on your screen.

**2. The key code** (`app/sidecar/files/design.py`):
```python
def apply_look(spec, look):
    d = dict(spec.get("design") or {})        # a copy: the AI's brief isn't changed in place
    if look != "custom":                       # "custom" = the AI's own colours, kept as shown
        d["theme"] = look                      # e.g. "nile", or a mix "nile+steel"
        d.pop("colors", None)                  # the look's colours, not the AI's one-off ones
        d.pop("motif", None)                   # the look's own crane drawing
    else:
        d["theme"] = "custom"
    return {**spec, "design": d}               # used for the picture AND the real deck
```

**3. Safety.**
- **Nothing is saved until you tap Use this.** Stop, or any answer that wasn't on the screen, makes nothing ("No look picked, so the deck wasn't made").
- **Rust checks your answer** against the looks it showed. A made-up look ("use:nile; rm -rf") is refused, and a look name is only lowercase letters and one "+" before it reaches the maker's command line.
- **The pictures can't run anything:** they are SVG drawings shown inside `<img>`, every text is escaped, and only PNG/JPEG/GIF pictures are kept inside. A test puts `<script>` and `onerror=` into a slide title and checks they come out as plain text.
- The AI's own colours can't be mixed (they were a one-off), and every look, mixes included, is checked to keep text readable (contrast 4.5 : 1 or more).

**4. How it looks.** `docs/img/looks_light.png` and `looks_dark.png` (desktop), `looks_light_390.png` and `looks_dark_390.png` (phone), `looks_mixrow_*.png` (the Mix row), `looks_mix_*.png` (your mix first) and `looks_deck_*.png` (the deck's card with its real slides).
```
make_file (pptx) → maker --looks → first slide × 3 → pictures → you tap
     ├─ 3 more → 3 new looks (never repeated)
     ├─ Mix    → "colours of A + style of B" shown first
     └─ Use this → full deck in that look → design check → card with the real slides
```

**5. What the tests found** (before → after):
- **"t 500" on Arabic slides (a real bug in the decks).** The new pictures showed "500 t" as "t 500" on an Arabic slide. The cause: every line of an Arabic deck was set right to left, even "500 t" or "1,200.000 KWD". PowerPoint follows the same direction rules, so the real deck had it too. Fix (`design.py` and `maker.py`): right to left only on lines that have an Arabic letter. A test keeps it.
- **A sum given as one line crashed the maker.** `"parts": "1,200.000 × 5 days + 350.000 transport"` (text instead of a list) crashed, and would have drawn one letter per box. Fix in one place, `maker.tidy_slides()`: a list field given as one text becomes a one-item list, word for word. A test keeps it.
- **The picture drew horizontal bars upside down.** PowerPoint draws the first bar at the bottom. Fixed in the picture.
- **Two mistakes in my own checks, fixed in the checker and said openly here:** (a) "a line with no Arabic must be left to right" is wrong for a short wrapped piece of an Arabic line (e.g. 🏗️ alone), which correctly stays right to left. That rule is now checked on the file's paragraphs. (b) The safety check flagged the harmless *text* "onerror=" written on a slide. It now checks the picture's real structure.
- **A table running off the bottom of the slide (found by the DS-M measurement).** A long table's rows were sized without counting the bottom margin, so the last row touched the edge. Fix in `design.lay_table`: row height = space left *minus the margin* ÷ rows. A test (`LongTable`) keeps it.
- **Results:** slide pictures 10,000 decks (seeds 1–10,000): **0 wrong**, 608 different shapes; held-out 2,500 on new seeds (3,000,001+): **0 wrong**, 511 shapes. Rust chat tests: 3 looks → 3 more → mix → deck, Stop, a look that wasn't offered, the AI's own colours first, answers checked (all pass).
- **DS-M, "better than before" measured, not claimed** (`measure_ds.py`, 200 decks of your kind of work, the SAME content made twice and scored by the same design check on the saved file):

| | before (old plain maker) | after (designed) |
|---|---|---|
| average score | 72.0 | **99.9** |
| lowest | 66 | 95 |
| pass (85 or more) | 11 of 200 | **200 of 200** |
| text cut, overlapping or at the edge | 200 | **0** |

Your target was an average of 85 or more and 0 cut: met. (The old maker's text boxes sit too close to the slide edge, and it repeats the same layout on almost every slide; those were its two problems.)

**6. Practice task.** Your "Fleet decks" assistant uses Site steel. You ask for a deck, tap **3 more**, then **Mix** with colours of Nile gold and style of Site steel. Which looks are on the first screen, which on the second, and what is first on the third? (First: Site steel, Nile gold, Blueprint. Second: Desert, Plain, "Nile gold colours, Site steel style". Third: your mix, then Desert and Plain.)

**7. New terms.**
| English | Egyptian Arabic | Meaning |
|---|---|---|
| look / theme | شكل / ثيم | a set of colours, fonts, stripe or grid, and a drawing |
| preview | معاينة | a small picture of the result before it's made |
| SVG | صورة متجهة (SVG) | a picture made of shapes and text, sharp at any size |
| escape (text) | تأمين النص | turning `<` and `&` into harmless text so nothing can run |
| bidi (bidirectional) | اتجاه النص المزدوج | the rules for mixing right-to-left Arabic and left-to-right English |
| fixture | بيانات تجربة جاهزة | ready-made real data a test or screenshot uses |

## Lesson 50 — Word and PDF in the same look (الوورد والـ PDF بنفس الشكل)

**1. What we built and why.**
*Everyday analogy:* a good company prints its quotes on its own letterhead: the same colours as its trucks and its sign. A customer who saw your presentation and then gets your quote should feel it's the same company.
*Real explanation:*
- **DS-W:** every Word or PDF the AI makes **without a company template** now gets the deck's look, exactly like the approved mock-up's "Quote Al-Sayer.pdf": a **header band** in the look's ground colour with the title and your brand name (Arabic name on Arabic pages), **headings** in the look's colour, **table headers** underlined in the accent, **total rows** on the look's panel colour, and an accent line at the end (with your contact line, if the brand kit has one).
- **Which look:** the assistant's look (Lesson 48) if one is in use, else the look the AI wrote in its brief, else your brand kit's colours, else Plain. A **company template keeps its own look**: code doesn't paint over your letterhead.
- **The paper stays white** (it is printed). Code picks a heading colour that reads on white, so "Site steel" headings are steel grey, not yellow.
- **Decided in one place:** `design.paper_look()` turns a look into page colours for both Word and PDF; `design.logo_file()` is now the one place that checks the logo for decks, Word and PDF.
- The file card says the look: "Arabic, right-to-left · **Nile gold look**".

**2. The key code** (`app/sidecar/files/design.py`):
```python
def paper_look(spec, brand):
    t, notes = theme_for(...)                       # the SAME theme as the deck (one place)
    paper = "FFFFFF"                                 # printed: the page stays white
    head = next((c for c in (t["bg"], t["accent"], t["second"])
                 if contrast(c, paper) >= 4.5), "14232A")   # first colour that reads on white
    band_ink = best_ink(t["bg"], t["ink"])           # title on the band: 7 : 1 or black/white
    small = t["accent"] if contrast(t["accent"], t["bg"]) >= 4.5 else band_ink
    total = t["panel"]                               # total rows, as on the mock-up
    return {"head": head, "band": t["bg"], "band_ink": band_ink, "small": small,
            "rule": t["accent"], "total": total, "total_ink": best_ink(total, band_ink), ...}
```

**3. Safety.**
- **Every text colour is checked** (4.5 : 1 or more), even with odd brand colours or the AI's own colours. 10,000 random looks: 0 unreadable.
- **Your brand name and contact are text, never code.** A name like `<img onerror=…> & Co` is escaped on the PDF page (a test checks it). The PDF page also has a rule (Content-Security-Policy) that only allows pictures written inside the page itself, so nothing can be loaded from the internet.
- **The logo is checked by its bytes**, not its name: a real PNG or JPEG up to 5 MB, a plain file in the brand folder (no shortcut/link). A "logo.png" that is really text is left out, and so is a name like `../../etc/passwd.png`.
- **Nothing is invented:** the band shows only what is in your brand kit. No contact saved → no contact line.
- **Your template wins:** with a company template, nothing changes (a test checks there is no band).

**4. How it looks.** `docs/img/paper_pdf_nile.png`, `paper_pdf_steel.png`, `paper_pdf_blueprint.png`, `paper_pdf_desert.png` (the real PDF made by the app from your Al-Sayer quote: LTM 1100 × 5 days × 1,200.000 + 350.000 transport = 6,350.000 KWD), and the file card `docs/img/pdf_card_{light,dark}.png`, `pdf_card_phone_{light,dark}.png`.
```
 ┌───────────────────────────────── band (look's ground) ─┐
 │ أدريجم والدبيكي        (brand name, accent)      [logo]│
 │ عرض سعر · مجموعة الساير  (title, band ink)              │
 └────────────────────────────────────────────────────────┘
   table header ─── accent line
   rows …
 ▓ الإجمالي                                   6,350.000 ▓  ← panel colour
 ════════════════ accent line ═══ contact (if saved)
```

**5. What the tests found.**
- **My PDF test would have blamed the app for a word it never wrote.** The "missing word" test takes one word out of the page and expects the check to notice. On designed pages it could pick a word of your brand name, which the AI never wrote, so the check correctly didn't ask for it. That is an unrealistic case, fixed in the generator (not the app) and said openly: only words the AI wrote are taken out.
- **My Word test had two holes, found by breaking the app on purpose:** with the total colours switched off it still passed (the seeds I tried had no table), and with the band switched off it crashed instead of reporting. Now it counts the total rows it expects and reports a missing band. Each deliberate break is caught.
- **Results:** colours 10,000 looks + 2,500 held-out: **0 unreadable** (120 shapes). Word: 2,500 designed quotes read back from the saved file (every word, the band with the title and brand name, every total row on the panel colour, heading colour and font): **0 wrong**. PDF: 10,000 printed pages (two in three designed, one in three plain; 7,500 clean, 1,300 with a word taken out, 1,200 with a table too wide): **0 false alarms, 0 not caught**, 2,334 shapes; held-out 2,500 on new seeds: 2,500 on new seeds (9,000,001+): **0 false alarms, 0 not caught**, 1,264 shapes.

**6. Practice task.** Your "Fleet decks" assistant uses Site steel (light grey ground, yellow accent). Ali asks it for a PDF. What colour are the headings, and why aren't they yellow? (Steel grey #5B6066: yellow on white is only about 1.6 : 1, too pale to read; the first colour that reads on white is used.)

**7. New terms.**
| English | Egyptian Arabic | Meaning |
|---|---|---|
| letterhead | ورق الشركة الرسمي | paper printed with the company's name and colours |
| header band | شريط العنوان | the coloured strip across the top of the page |
| contrast ratio | نسبة التباين | how much darker one colour is than another (4.5 : 1 = easy to read) |
| style (in Word) | ستايل (في الوورد) | a saved set of font and colour that every heading uses, still editable in Word |
| Content-Security-Policy | سياسة أمان المحتوى | a rule inside a web page saying what it may load |


## Lesson 51 — Word pages as pictures, and LibreOffice only after your yes (صفحات الوورد كصور، وLibreOffice بس بعد موافقتك)

**1. What we built and why.**
*Everyday analogy:* a tailor doesn't hand over a suit straight from the pattern on paper. He puts it on the dummy first and looks at it. Until now the app made Word files "on paper" only: code read the words back from the file, but nobody looked at the **page**.
*Real explanation:*
- **DOC-U4:** after a Word file is saved, **LibreOffice** (a free office program, used unchanged as a separate program) opens a **copy** without a window and prints it to PDF. The same page check as for PDFs (Lesson 46) then reads it: every word there, nothing past the page edge, no empty page. It also makes small page pictures for the file card.
- **Looking at the pages found a real bug in every Arabic Word file since Lesson 42:** the Arabic paragraphs sat on the **left**. In Word, "align right" on a right-to-left paragraph means "align to the end", and the end of an Arabic line is the left. Fixed: on right-to-left paragraphs the app no longer sets an alignment, so Word starts them on the right.
- Also found and fixed: the Arabic title was small and not bold (Word keeps a separate size and bold for Arabic text: `szCs`, `bCs`). Tables had black grid lines (now light lines, with the header underlined in the look's colour). Equal column widths split "100" across two lines (each column now gets at least its longest word). Pages are now A4.
- **LibreOffice isn't on Ali's laptop yet, and it's ~350 MB.** So the card on a Word file says why there are no pictures, with a **Get LibreOffice** button. The app reads the real size and checksum from LibreOffice's website, then asks: "Download LibreOffice 26.8.3? 357 MB, free (MPL-2.0 licence)…" → **Download / Not now**. Progress shows, Cancel works, and every failure is said in plain words.

**2. The key code** (`app/desktop/src-tauri/src/office.rs`, `OfficeDesk::start`):
```rust
pub fn start(&self, seen: &Offer, emit: Emit) -> Result<(), String> {
    let offer = self.offer.lock().unwrap().clone();       // the offer that was SHOWN to Ali
    if offer.as_ref() != Some(seen) { return Err("not_asked".into()); } // any other → refused
    // in the background:
    //  1. download: resume, exact size, SHA-256 must match LibreOffice's own .meta4 file
    //  2. verify: Windows signature must be Valid AND from "The Document Foundation"
    //  3. unpack: msiexec /a into tools/libreoffice.new (nothing installed in Windows)
    //  4. soffice found inside? → rename .new to libreoffice (old copy kept until then)
    //  5. the installer is deleted
}
```
- Line 2–3: the app can only download **exactly** what Ali saw: same version, size and checksum. A changed offer is refused.
- Steps 1–2: two locks. A file that is changed on the way fails the checksum. A file that isn't really LibreOffice's fails the signature.
- Step 4: if unpacking breaks halfway, the old working copy stays.

**3. Safety.**
- **Nothing is downloaded before your yes.** A test proves no folder and no byte exist before Download is tapped.
- **No space surprise:** it needs 4 × the download free (unpacking) and checks that before starting.
- **Your file is never touched:** LibreOffice works on a copy in a temporary folder, with its own throw-away settings (never yours), no network and a 90-second limit. A test checks the saved file's fingerprint (SHA-256) is the same after, and that nothing else is left in your folder.
- **Without LibreOffice nothing breaks:** the file is still made and checked by code. Only the pictures are missing, and the card says so.
- **Licence:** MPL-2.0 allows commercial use of the program as it is; the app doesn't change or ship LibreOffice's code, it downloads the official installer only when you ask.
- **Said openly — not tested here:** the real download, the Windows signature check and `msiexec` unpacking can only run on Windows. Here they are replaced by stand-ins in the tests (`tests/office.rs`). They must be tried on the PX13.

**4. How it looks.** The card: `docs/img/office_ask_{light,dark}.png`, `office_ask_phone_{light,dark}.png`, `office_progress_light.png`, `office_ready_{light,dark}.png`, `office_failed_light.png`. The real Word page drawn by LibreOffice: `docs/img/office_word_page.png` (Al-Sayer quote: LTM 1100 × 5 days × 1,200.000 = 6,000.000 + 350.000 transport = **6,350.000 KWD**, Arabic on the right).
```
 [DOCX] Letter Al-Sayer.docx
        Arabic, right-to-left · template: Adrighem letter.docx
        No page pictures yet: Word pages are drawn by LibreOffice (free)…  [Get LibreOffice]
          → Download LibreOffice 26.8.3? 357 MB, free (MPL-2.0)…  [Download] [Not now]
          → Downloading: 179 MB of 357 MB (50%)  ▓▓▓▓▓░░░░░  [Cancel]
          → ✓ LibreOffice is ready: new Word files get page pictures and a page check.
```

**5. What the tests found.**
- The alignment bug above (found by the page pictures, not by reading the file — that's why pictures matter).
- **Seed 15 "missing 100":** a false alarm caused by the app, not the check. Equal column widths split "١٠٠" across two lines. Fixed in the maker (widths by content), not in the test.
- **My own test mistakes, said openly:** in the Python generator a check had dead code that never ran (removed). In `tests/office.rs` one assertion compared the status with itself and could never fail; it now checks "not the app's copy" before the download and "the app's copy" after.
- **Results:** first 10,000 Word files: 10 wrong, all "KWD" split as "KW / D" (a real layout bug, fixed: capitals are wider and cell padding counts). Full re-run on the fixed code: **10,000 Word files: 0 wrong** (7,572 normal + 2,428 must-catch, 548 shapes, 11,513 pages read back); **held-out 2,500 (new seeds 8,000,001+): 0 wrong** (1,894 + 606, 416 shapes, 2,831 pages). The same 10 "KWD" seeds now pass.

**6. Practice task.** The download stopped at 200 MB of 357 MB because the Wi-Fi dropped. What does the card say, and what happens when you tap Try again? (The connection line. The app asks the size again; the downloader continues from 200 MB because the part already downloaded is kept, and the whole file is still checked by SHA-256 at the end.)

**7. New terms.**
| English | Egyptian Arabic | Meaning |
|---|---|---|
| headless | من غير شاشة | a program running with no window |
| right-to-left (bidi) | من اليمين للشمال | text direction for Arabic; in Word "right" means "end" on such a paragraph |
| checksum (SHA-256) | بصمة الملف | a long number made from the file; one changed byte changes it |
| digital signature | توقيع رقمي | proof that a file comes from who it says (here The Document Foundation) |
| unpack (msiexec /a) | فك الملفات | taking the files out of the installer without installing in Windows |
| licence (MPL-2.0) | الرخصة | the rules for using the program; this one allows commercial use as it is |

## Lesson 52 — Your own files: a new copy every time, checked against the original (ملفاتك: نسخة جديدة كل مرة، ومتراجعة على الأصل)

**1. What we built and why.**
*Everyday analogy:* a good office clerk never writes on your original contract. They photocopy it, write on the copy, then hold the copy next to the original and check that only what you asked for changed.
*Real explanation:*
- **DOC-U5 (engine part):** `app/sidecar/files/own_files.py` does six jobs on Ali's own PDF and Word files: **read** (pages, text, form fields, {{blanks}}), **merge**, **split**, **pages** (keep / re-order / turn PDF pages), **fill** (a PDF form or a Word file's `{{name}}` / `«name»` blanks), and **replace** (change words in a Word file).
- **The AI decides what; code does it and checks it** (Ali's rule AI1). After each job, code reads the new file back and compares it with the originals: same pages in the asked order, every filled value there, and every other word exactly the same. If anything differs, the new file is deleted and the AI is told why, so Ali never opens a wrong copy.
- **Word splits words into pieces** ("runs"). `{{client}}` can be stored as `{{cli` + `ent}}`. The code joins the pieces, finds the words, and puts the new text in the first piece, so the bold and the font stay the same.
- **Arabic in a PDF form:** the form's own font can't draw Arabic. The PDF reader inside Edge then showed "مجموعة الساير" as "رياسلا ةعومجم". Now Arabic values are printed onto the page by the app's browser engine, joined and right to left, exactly inside the box. That box stops being editable, like a form filled in by hand.
- **Which files the AI may touch** (`own_tool.rs`): only files Ali gave the chat, or files directly in Documents/Super App, found by name only. "../", full paths, folders and shortcuts (links) are refused.
- **How Ali gives the file** (📎, drop, recent files, naming it) is his pick: options page https://claude.ai/artifact/RqyeYecMNDW3MHsR9ZoNY4. He picked all of them (F1–F5, R1–R3) and OK'd the combined page (U1–U8); the visible part is Lesson 53.

**2. The key code** (`own_files.py`, `run`):
```python
before = {f: sha(f) for f in files}            # fingerprint of every original
made = op_merge(files, out_dir)                # …or split / pages / fill / replace
untouched = all(sha(f) == h for f, h in before.items())
problems = [p for _, bad in made for p in bad]  # each job checked its own result
if not untouched: problems.append("the original changed")
if problems:
    for path in made_paths: os.remove(path)     # a wrong copy is never left for Ali
    return {"ok": False, "refused": "check_failed", "detail": ...}
```
- Line 1: a SHA-256 fingerprint of each original before anything runs.
- Line 4: the same fingerprint after. One changed byte would be caught.
- Lines 6–8: any problem → the new file is removed and the AI is told why.

**3. Safety.**
- **Never replaces a file:** the new copy is "Quote (edited).pdf", then "Quote (edited) 2.pdf" if that name is taken. A test puts a file with that name in the folder first and checks it's untouched.
- **Only real files:** a file is judged by its first bytes, not its name. A program renamed "x.pdf" is refused. A password-locked PDF is refused as "locked" (the app never guesses passwords). The limit is 100 MB and 2,000 pages.
- **No half copies:** Word parts the code can't copy safely (charts, embedded files, footnotes, comments) are refused for merge/split, with the reason.
- **PDF words are not edited** (a PDF has no paragraphs to change safely). The AI is told to make a new PDF instead.
- **Nothing leaves the laptop**, and nothing extra appears in Ali's folder: temporary files go to a temp folder that is removed.

**4. How it looks.** The options page above shows each way on the real chat window, with Ali's examples: merge 1 + 2 = 3 pages; 7 days × 1,200.000 = 8,400.000 + 350.000 = 8,750.000 KWD; split 12 = 4 + 8 pages.
```
 you ─ Quote Al-Sayer.pdf + Terms.pdf ─▶ own_file(merge) ─▶ Quote Al-Sayer (merged).pdf
                                            │ checks: 3 pages = 1 + 2, each page's words = its source page
                                            │ originals' fingerprints unchanged
                                            └─ wrong? → copy deleted, AI told why
```

**5. What the tests found.**
- **Turned pages read differently:** after turning a page, its words come out in a different order, so my first check called correct pages wrong. Fixed in the app's check: it compares each page's words, not their order.
- **Arabic form values drawn backwards** in Edge's PDF reader. Fixed by printing them with the browser engine (above). The check reads them back the way pages.py reads Arabic (both directions).
- **Locked PDFs said "failed" instead of "locked"** when only read. Found by a unit test; the generator had no locked case, so one was added. Fixed in the one place every job passes through.
- **The app's own run (python3 -I) couldn't find its helper files**, so merged PDFs had no page pictures. The in-process generator couldn't see this; the Rust test that runs the real command did. Fixed the same way maker.py does it.
- **Breaking the app on purpose:** a value never printed, a page dropped from a merge, and a find-and-replace that ignores split runs were each caught by the generator.
- **The order of the AI's pairs mattered (a real bug, found when the generator got wider):** "replace day → …, Monday → …" changed the "day" inside "Monday" first, so "Monday" was then "not found". Now every pair is replaced in **one pass**, left to right, the longer text winning where two start at the same place, and nothing just written is read again. Word fill uses the same pass. Two pairs with the same old text are refused. Test: `test_pair_order_never_matters` (both orders give the same file).
- **Said openly about the generator:** its "shape" count was first just job + mode (27 shapes). I made it count each file's real make-up (pages, paragraphs, tables, names). With that, 10,000 cases had only 46.6 % different shapes, under the 60 % aim. So I widened the generator's ranges (1–30 PDF pages, 1–20 paragraphs, 1–8 headings). That is real variety, and it found the bug above. The "fake .pdf" read case now expects "listed, can't open yet", because Ali's U3 says any type is accepted.
- **Results:** **10,000 cases: 0 wrong** (2,500 must-refuse, 6,585 shapes = 65.8 %); **held-out 2,500 (seeds 9,500,001+): 0 wrong** (625 must-refuse, 2,099 shapes = 84.0 %); unit sample 2,500 (seeds 500,001+): 0 wrong after the fix (1 wrong before: seed 502,089).

**6. Practice task.** Ali gives "Letter Al-Sayer.docx" and says "change 5 days to 7 days". In the file, "5 days" is stored as two runs: "5 da" (bold) and "ys". What does the new copy contain, and is "7 days" bold? (Yes: "7 days" goes into the first run, which is bold, and the second run becomes empty. Everything else is checked to be word for word the same, and the original isn't touched.)

**7. New terms.**
| English | Egyptian Arabic | Meaning |
|---|---|---|
| run (in Word) | قطعة نص | a piece of text with one formatting; one word can be split over several |
| form field | خانة في الفورم | a box in a PDF you can type into |
| placeholder / blank | فراغ للملء | a spot like {{client}} waiting for a value |
| fingerprint (SHA-256) | بصمة الملف | a number made from the file; one changed byte changes it |
| flatten | تثبيت على الصفحة | turning a typed box into printed text on the page |
| symbolic link (shortcut) | اختصار | a file that points to another file; never followed here |

## Lesson 53 — Giving the chat your files: 📎, drop a folder, recent files, or just name it (إزاي تدي الشات ملفاتك)

**1. What we built and why.**
*Everyday analogy:* handing papers to a clerk. You can hand over one sheet, a whole box file, or say "the Al-Sayer quote in the cabinet". A careful clerk takes a box file as one item, says "I found these two, use them?" before opening the cabinet, and never writes on your papers.
*Real explanation* (Ali's OK U1–U8, 2026-12-06):
- **U1 📎 menu:** Files… (any type, several at once) or A folder…. Windows' own picker opens from Rust (`tauri-plugin-dialog` 2.9.0, Apache-2.0/MIT). The screen never gets file access.
- **U2 drop:** drop files or a whole folder anywhere on the chat. The chat lights up as a drop area. A folder brings every file inside it, subfolders too, up to 200 (sorted by name), as **one chip**: "📁 Invoices Nov · 12 PDFs · 17 pages". Hidden files, shortcuts (links) and Office lock files (`~$…`) are skipped.
- **U3 any type:** PDF, Word, Excel, CSV, PowerPoint, text and code are read. Pictures and other files are attached and listed. The card says plainly when the app can't open a type yet. The table sits in the 📎 menu.
- **U4 recent files** above the type box: files in Documents/Super App and files given before. A tap adds the chip (the screen sends the **name**, never a path).
- **U5 name it:** "merge the Al-Sayer quote with the Terms". The AI may name a file directly in Documents/Super App, but the app first asks "I found these in Documents/Super App: … Use these 2 / Choose other files…". Nothing is opened before the tap.
- **U6:** all ways work together. The chips show on Ali's message, also in a reopened chat.
- **U7:** the AI only sees files given to **this** chat (a new chat starts empty). Results are new copies (Lesson 52).
- **U8 result cards:** R1 the list of changes, R2 boxes filled / left empty, R3 page counts that add up ("4 + 8 = 12 pages"), each with Open / Folder.

**2. The key code** (`src-tauri/src/own_tool.rs`, `resolve`):
```rust
let parts: Vec<&str> = n.split('/').collect();
if n.contains(['\\', ':', '\0']) || parts.iter().any(|p| p.is_empty() || p.starts_with('.')) {
    return Err(short());                                  // no "C:\", no "..", no hidden names
}
if let Some((_, p, _)) = labels(given).iter().find(|(l, _, _)| l.to_lowercase() == n.to_lowercase()) {
    return Ok(Found::Given(vec![p.clone()]));             // a file Ali gave this chat
}
// a folder's name → all its files; else a plain name in Documents/Super App → Found::AppFolder
```
- Line 2: a name with a drive, a backslash, ".." or a hidden part is refused before anything is looked up.
- Line 5: a name is matched only against what Ali gave **this** chat ("Invoices Nov/week 2/a.pdf").
- Last line: a file Ali didn't give comes back as `AppFolder`. `run` then asks "Use these?" and uses it only after Yes.

**3. Safety.**
- **No paths on the screen:** chips, recent files, reopened chats and drops carry names only. This session found that the **drop** event still sent full paths to the screen, and fixed it (`.clean()` like the 📎 picker).
- **Refusals carry a short code only** ("not_given", "locked"…). A helper message that starts with a path becomes "failed", never a made-up code (a new test caught "/home/x" turning into "homexy").
- **Ask first:** a named file outside the given ones is a question card, never a silent read.
- **Limits:** 200 files per folder, 12 subfolder levels, no shortcuts followed.

**4. How it looks.** `docs/img/own_menu_*` (📎 menu + type table), `own_drop_*` (drop area), `own_merge_*` (folder chip on the message + R3 card: "17 pages = 12 files (1+1+2+1+3+1+1+2+1+1+1+2)"), `own_ask_*` (Use these 2), `own_r1_*` (3 changes, 8,750.000 KWD), `own_r2_*` (Arabic value), `own_r3_*` (4 + 8 = 12). Light + dark, 1280 + 390.
```
 [📎] ─▶ Files… / A folder…  ─┐
 drop ─────────────────────────┼─▶ chips (names only) ─▶ Send ─▶ this chat's files ─▶ own_file
 recent file tap ──────────────┘                                    ▲
 "the Al-Sayer quote" ─▶ found in Documents/Super App ─▶ [Use these 2] ┘
```

**5. What the tests found.**
- The **drop path leak** and the **refusal-code bug** above (fixed, each with a test).
- The phone screenshot showed the **📎 menu see-through in dark** (text behind it mixed in) and too tall: now a solid panel that scrolls.
- **Card lines generator:** 10,000 random result cards, every number and name shown exactly: **0 wrong**, 79.7 % different shapes; held-out 2,500: 0 wrong. At first my shape key counted only job + list lengths (28 %); it now counts the values, names and page counts that really vary. The cards themselves were not changed for this.
- Rust: `tests/own_tool.rs` 6 tests (folder walk, 200 cap, hidden/links skipped, chips + recent, names only, ask Yes/No, merge of a given folder with the originals byte for byte the same).

**6. Practice task.** You drop a folder "Site photos" with 8 JPGs and a hidden ".DS_Store", then ask "merge them into a PDF". What does the chip say, and what does the AI answer? ("📁 Site photos · 8 pictures"; the hidden file is skipped. Merge works on PDF and Word only, so the AI says plainly that pictures can't be merged yet. Looking at pictures needs a vision model on the PX13.)

**7. New terms.**
| English | Egyptian Arabic | Meaning |
|---|---|---|
| attach | إرفاق | giving a file to the chat |
| drag and drop | اسحب وافلت | moving files with the mouse onto the window |
| chip | شريحة صغيرة | the small rounded label showing a file or folder |
| file picker (dialog) | نافذة اختيار الملفات | Windows' own window for choosing files |
| path | مسار الملف | the full address of a file, like C:\Users\Ali\… |
| subfolder | فولدر جوه فولدر | a folder inside another folder |

## Lesson 54 — Teaching the app with your corrections (تعليم البرنامج بتصحيحاتك)

**1. What we built and why.**
*Everyday analogy:* a new employee keeps a small notebook. When the boss says "no, the Grove is 850.5 KWD a day, not 1,200", he writes it down. Next time a customer asks about the Grove, he opens the notebook first. Every few weeks the boss quizzes him on the notebook to make sure he still remembers.
*Real explanation* (Ali's OK L-U1–L-U5, 2026-12-06, combined Phase 1 page):
- **L-U1:** "✎ Correct this" under every finished answer → "What's the right answer?" → **Save correction**. The app keeps your question, the wrong answer and your right answer, exactly as typed.
- **L-U2:** "Corrections" in the sidebar: every correction with **On**, **Edit**, **Delete** (to the trash, with **Undo**).
- **L-U3:** a similar question later → **code** picks the corrections whose question fits (same key words in English or Arabic, at most 3; a follow-up like "And the Grove for 3 days?" also looks at the question before it). The AI is given them as examples. Then **code reads the answer**: your right number is there → "📘 Used 1 of your corrections". Only the old wrong number is there → the AI is told once and rewrites before you see it.
- **L-U4:** every correction is also a test. After an update (a new app version or other models), each question is asked again in a quiet moment; the screen shows ✓ passed / ✗ failed (with what the AI said). "Test all again" asks first (~40 s per question).
- **L-U5:** stays on the laptop (`<data>/corrections/corrections.json`) and is in the backups. This change also put the **assistants and brand kit** into the backups (they were missing).

**2. The key code** (`src-tauri/src/corrections_store.rs`, `verdict`):
```rust
let q = plains(&c.question);                                          // numbers already in the question
let right: Vec<String> = plains(&c.right).into_iter().filter(|n| !q.contains(n)).collect();
let wrong: Vec<String> = plains(&c.wrong).into_iter()
    .filter(|n| !right.contains(n) && !q.contains(n)).collect();      // only the wrong answer's own numbers
let mut seen = plains(answer);
for t in tool_texts { seen.extend(plains(t)); }                       // "3*850.5" in the maths tool counts
if right.iter().any(|n| seen.contains(n)) { return Verdict::Used; }
if wrong.iter().any(|n| plains(answer).contains(n)) { return Verdict::Contradicts; }
```
- `plains` turns every way of writing a number into one form: "1,200", "1200", "١٬٢٠٠" → "1200"; "850.50" → "850.5".
- Line 1: the question's own numbers (like "900" in "GMK 900") never count as proof.
- The last two lines: your number seen → used; only the old wrong number → contradicts (rewrite once).

**3. Safety.**
- **Never stored:** text that looks like a password, a code or a card number is refused (the same check as Memory).
- **Safe file:** written to `.tmp` then renamed; the copy before is kept as `.bak`; a broken file is never overwritten.
- **The right model:** a correction about "LTM 1100" is **not** given for a question about "LTM 1300" (same series, other number). Without this rule the 10,000-case generator showed the sibling model being given; with it, 0.
- **Honest chip:** "📘 Used" shows only when code saw your number in the answer (or in the maths tool's input), never just because the correction was given.
- **The re-check waits** while a chat is answering and never runs during your work; if nothing could be asked, it tries again later.

**4. How it looks.** `docs/img/corr_card_*` (the card under the 1,200 KWD answer), `corr_used_*` ("3 days × 850.5 KWD = 2,551.50 KWD." with "📘 Used 1 of your corrections" and "✓ checked by code"), `corr_screen_*` (passed, failed with the AI's words, off). Light + dark, 1280 + 390.
```
 answer ─▶ [✎ Correct this] ─▶ "850.5 KWD per day…" ─▶ corrections.json (+ backups)
 new question ─▶ code picks (≤ 3) ─▶ AI answers ─▶ code reads: used? contradicts? ─▶ 📘 chip / one rewrite
 update ─▶ each question asked again ─▶ ✓ / ✗ on the Corrections screen
```

**5. What the tests found.**
- **Re-check bug:** a correction with no numbers ("who signs the KOC permit") passed its test even when the AI repeated the mistake. Now such a test passes only when your own words are in the answer (test `recheck_pass_fail_and_no_answer`).
- **Sibling model** (above): found by the generator; fixed in `relevant` (`models`, `other_model`).
- **Wording:** "these 1 questions" → "this question" (test fixed to the exact sentence).
- **"What happened"** had no line for a saved correction; a new test now reads every event type Rust records and checks each has its own line (it fails if the line is taken away).
- Generator: **10,000** cases (Arabic/English, Egyptian/formal, follow-ups, 0–5 other corrections, the sibling model, HARD: double spaces, line breaks, direction marks, Eastern digits, capitals, emoji, plurals): **0 wrong, 99.9 % different shapes**. Held-out 2,500 (HARD) + 2,500 (plain): 0 wrong. Proven able to fail: with the sibling rule switched off it fails at once.
- Limit said openly: if the AI writes only a total made from the old wrong number (3 × 1,200 = 3,600) without the 1,200 itself, code can't tell; the answer is shown with no 📘 chip.
- Not measured yet: the real models on the PX13 (how often they follow a correction).

**6. Practice task.** You corrected "Who signs the KOC permit?" → "The site safety officer, never the driver". A week later the AI answers "The safety officer signs it." Does the test pass? (Yes: your own words "site"/"safety"/"officer" are mostly there. If it said "The driver signs it", it fails and the screen shows that sentence in coral.)

**7. New terms.**
| English | Egyptian Arabic | Meaning |
|---|---|---|
| correction | تصحيح | the right answer you give after a wrong one |
| example (few-shot) | مثال بيتعلم منه | a past question + right answer given to the AI before it answers |
| verdict | حكم | what code decides after reading the answer: used / contradicts / unclear |
| regression test | اختبار إن الغلط مايرجعش | asking the same question again after a change to be sure it's still right |
| trash / undo | سلة المحذوفات / تراجع | deleted items wait there so you can bring them back |

## Lesson 55 — "Ask Claude" without sending anything (اسأل Claude من غير ما البرنامج يبعت حاجة)

**1. What we built and why.**
*Everyday analogy:* before you show a client's file to an outside expert, you black out the client's name and the prices with a marker, write "Client A", "R1" in their place, and keep a key on your desk. The expert answers with "Client A" and "R1"; you read the answer with your key and put the real names back. You carry the paper yourself; nobody posts it for you.
*Real explanation* (Ali's OK Q-U1–Q-U5, 2026-12-06):
- **Q-U1:** a coral line "… Ask Claude?" shows only when **code's check of this answer failed** (a number not in the tools' results, a web number with no source, a cited sentence that doesn't match) or when the strength tests say the laptop is below 70 % for that kind of question (that part switches on when S is built).
- **Q-U2:** under every finished answer: **Copy** and **✦ Ask Claude**.
- **Q-U3:** the app writes the prompt: why (weak / check failed / second opinion), your question as typed, what the laptop found (the answer + the maths tool's work + what code's check found), "Please answer step by step, with the numbers." Client names (from your Memory: clients, companies, people), prices, phone numbers and e-mails are hidden by default (Client A, R1, Phone 1, Email 1); one switch shows them. Edit lets you change the text.
- **Q-U4:** **Copy prompt**. If Windows refuses the copy, the text is selected so Ctrl+C works. The app sends nothing and has no connection to Claude.
- **Q-U5:** paste Claude's answer back: your names and prices are put back, **code works out every sum again** ("2 × 1,200 KWD = 2,600 is wrong: code gets 2400"), and **Save as a correction** keeps it (Lesson 54) with your real words.

**2. The key code** (`src/claudeText.ts`, `mask`):
```ts
out = out.replace(PRICE, (m, a, b, c) => {          // "1,200 KWD", "KWD 850.5", "سعر ١٬٢٠٠"
  const p = plainNumber(a ?? b ?? c ?? m);           // one form for every writing: "1200"
  if (!prices.has(p)) prices.set(p, `R${prices.size + 1}`);
  return add(prices.get(p)!, m);                      // same price → same label; the key keeps "1,200 KWD"
});
// the same price written bare elsewhere ("5*1200" in the maths tool) gets the same label;
// a number with a unit after it ("1200 t") or a model name before it ("LTM 1100") stays
```
- Line 2: `plainNumber` makes "1,200", "1200" and "١٬٢٠٠" the same number.
- Line 4: `add` remembers label → real text, so `unmask` can put it back in Claude's answer.

**3. Safety.**
- **Nothing is sent.** There is no network code in this feature at all; you copy and paste yourself.
- **Hidden by default**, and the hidden parts are marked in the prompt so you can see what was hidden before you copy.
- **The screenshot found a leak:** prices were hidden in the sentences but still written bare in the maths tool line ("5*1200 + 3*850.5") and in code's check ("2,600"). Fixed in the one place (`mask`), with a unit test and a generator case.
- **Claude's sums are checked with exact fractions** (no rounding on the way): at first the checker used ordinary decimals, and for totals in the billions a wrong answer could pass. Now exact.
- Said openly: totals the laptop worked out (like 9834.225) are not prices as written and stay visible, as in the mock-up; a client name that is not in your Memory is not known to code and is not hidden. Add the client to Memory ("Al-Sayer Group: …") and it is.

**4. How it looks.** `docs/img/claude_card_*` (coral line, Copy / Ask Claude, the prompt with Client A, R1…R6 marked), `claude_paste_*` (Claude's answer pasted: "Your 4 hidden names and prices were put back", "✓ 3 sums checked by code", Save as a correction). Light + dark, 1280 + 390.
```
 answer ─▶ code's check failed? ─▶ "… Ask Claude?"      [Copy] [✦ Ask Claude]
 prompt (written by code) ─▶ mask: Client A, R1 … ─▶ [Copy prompt] ─▶ you paste in Claude
 Claude's answer ─▶ you paste here ─▶ unmask ─▶ code checks the sums ─▶ [Save as a correction]
```

**5. What the tests found.**
- The sum checker put each sign on the wrong number ("a + b" worked as "a − b"); letters followed name length, not reading order; "للساير" (ل + الساير) wasn't hidden; a negative result couldn't be read; floats in the checker (above); the bare-price leak (above); a list comma ("R5, 2,600") stopped the bare price from being hidden. All fixed.
- Also fixed on the way: "855.15, 2,600 still **isn't**" → "still **aren't**" when there are several numbers (tools check line, now tested).
- Generators: hiding 10,000 HARD (capitals, spaces for "-", direction marks, Eastern digits, 10 currencies before/after, phones, e-mails, the maths tool repeating a price bare): **0 wrong, 72.0 % shapes**; held-out 2,500 HARD + 2,500 plain: 0 wrong. Sums 10,000 HARD (2–4 numbers, × + − *, units, Eastern digits, thousands commas, sums up to 10¹⁵): **0 wrong, 95.5 % shapes**; held-out 5,000: 0 wrong. Both proven able to fail (with the bare-price rule off: 2,224 wrong; with × not before +: 4,283 wrong).
- Said openly: my first generators had two mistakes, fixed in the generator, not in the app: they computed the "true" sum with floats (wrong above 9 × 10¹⁵), and they looked for a hidden price's bare number even where the same number meant tonnes. The sums shape key first had a fake part (`seed % 97`); it now counts real shapes. The hiding shape key was too coarse (49.5 %); it now counts which client, spelling and number format.

**6. Practice task.** Your Memory has "Kharafi National: pays in 60 days". You ask: "Kharafi wants 3 days of the LTM 1100 at 1,150 KWD a day, total?" Which parts of the prompt are hidden? (The price becomes R1. "Kharafi" alone stays visible: the name in Memory is "Kharafi National", and "National" is not a word like "Group" or "Company" that code strips. Add "Kharafi: …" to Memory, or write the full name. This is why the hidden parts are marked: look at them before you copy.)

**7. New terms.**
| English | Egyptian Arabic | Meaning |
|---|---|---|
| prompt | البرومبت (الرسالة للذكاء الاصطناعي) | the text you give an AI to answer |
| mask / redact | تخبية / تشطيب | replacing private words with labels before sharing |
| clipboard | الحافظة | where Copy keeps text until you Paste |
| exact fraction | كسر مضبوط | a number kept as top/bottom whole numbers, so no rounding errors |
| second opinion | رأي تاني | asking another expert to check an answer |


## Lesson 56 — Which model answers, and "the big brain instead" (مين الموديل اللي بيرد، و"خلّي العقل الكبير يرد")

**1. What we built and why.**
*Everyday analogy:* in your office, an Arabic contract goes to the Arabic lawyer, a big calculation to the chief engineer. When the lawyer is out and must be called in, the receptionist says "Arabic contract → our Arabic lawyer, he's here in 6 minutes". And if you don't like his answer, you can say "let the chief engineer answer this one instead" — just this once; tomorrow the Arabic contracts go to the lawyer again.
*Real explanation* (Ali's OK R-U1–R-U4, 2026-12-06):
- **R-U1:** before the answer, **only when the app had to switch model** (load one into memory): "🔀 Arabic question → the Arabic expert (Jais-3) · loaded in 6.1 s". No switch = no line (no noise).
- **R-U2:** after the answer, which model answered, as before. The load time is said **once** (it moved from this line to the R-U1 line).
- **R-U3:** "Answer with the big brain instead": one tap asks the same question again as a new turn, with the big brain **for this one question only**; the next question is automatic again. The big brain itself never gets the button.
- **R-U4:** the goal "a switch takes ≤ ~10 s" can only be measured on the PX13 with the real models: still open.

**2. The key code** (`src/chatText.ts`, `routeLine`):
```ts
const ms = turn.loadMs ?? turn.done?.load_ms ?? 0;      // one source: live chat and reopened chat agree
if (!turn.model || !(ms > 0) || isTool(turn)) return "";  // no switch, or code answered → no line
const who = manual ? "Your pick" : t("route.q." + job);  // "Arabic question"
const role = turn.why === "best"                          // the job's own first choice only
  ? t("route.who." + job, { model: name })                // "the Arabic expert (Jais-3)"
  : name;                                                  // a stand-in is named as it is
return t("route.line", { who, role, s: secs(Math.max(ms, 100)) }); // never "0.0 s"
```
- Rust (`chat.rs`) sends one new event, `route` {model, job, load_ms, other}; `other` is the big brain when another model answered (`ModelsDesk::brain()`).
- The button sends `model` with the question; Rust takes it for **one** question (`set_model_once`, emptied with `take()`), and only if it is a model on the list.

**3. Safety.**
- The one-question pick is checked against the model list in Rust (an unknown name is ignored, never loaded).
- It never changes your chat pick or the automatic choice (tested: `brain_and_one_question_pick`).
- Your question is sent again word for word, as you typed it; nothing leaves the laptop.

**4. How it looks.** `docs/img/route_switch_*` (the 🔀 line, the answer, the model line, "Answer with the big brain instead"), `route_brain_*` (the same question again: "🔀 Your pick → … · loaded in 9.4 s", no button). Light + dark, 1280 + 390. Load times in the pictures are preview examples.
```
question ─▶ job ─▶ model ─▶ already in memory? ── yes ─▶ answer (no 🔀 line)
                                   └─ no ─▶ load (6.1 s) ─▶ 🔀 line ─▶ answer ─▶ [big brain instead] ─▶ once
```

**5. What the tests found.**
- A load of 1–49 ms printed "loaded in **0.0** s" → at least 0.1 s.
- A **stand-in got the expert's title**: "Coding question → the coder (Qwen3 Next big brain)" when the coder wasn't there → the title only when the job's own first choice answered.
- The older chat generator caught a **live vs reopened mismatch**: the reopened chat said the load time before the answer, the live one after → one source for the number.
- Generator `tests/routeText.test.ts`: 10,000 HARD (Arabic/English, every job, tools, stand-ins, your pick, stopped answers, errors, reopened chats, odd load times, Arabic model names): **0 wrong, 81.2 % shapes**; held-out 9,000 + 2,500 plain: 0 wrong. Proven to fail: titles rule off 1,968 wrong; "0.0 s" rule off 216; stopped-answer rule off 1,265.
- Said openly: my first generator had a mistake of its own (expected English digits on Arabic screens, and a "0.0" search that matched the zeros inside "100000.0"), fixed in the test. One old expectation changed **by design**: "loaded in 0.4 s" moved from the line after the answer to the 🔀 line.
- Rust: `models_desk` + `chat_real` (the real-engine test also checks the route event and the one-question pick; it runs only where the real engine is, i.e. CI/PX13).

**6. Practice task.** You ask "اكتبلي كود بايثون يحسب الضريبة" (Arabic words, a coding job). The coder model isn't downloaded, so the big brain answers. What does the 🔀 line say, and is there a "big brain instead" button? (Answer: "🔀 Coding question → Qwen3 Next … · loaded in …" with **no** "the coder" title, because it's a stand-in; and no button, because the big brain already answered.)

**7. New terms.**
| English | Egyptian Arabic | Meaning |
|---|---|---|
| router | الموزّع (اللي بيوزّع الأسئلة) | the part that decides which model answers |
| switch / swap | تبديل الموديل | taking one model out of memory and loading another |
| fallback / stand-in | البديل | the model used when the right one isn't there |
| one-shot override | اختيار لمرة واحدة | your choice for one question only |
| event | حدث | a small message from Rust to the screen ("route", "done") |

## Lesson 57 — Strength tests: how strong is the laptop, honestly? (اختبارات القوة: اللابتوب قوي قد إيه بصراحة؟)

**1. What we built and why.**
*Everyday analogy:* before you send a new crane operator to a big job, you test him: easy lifts first, then harder ones, and you write down how many he got right at each level. You don't trust his word; the load cell (the scale on the hook) decides. Where he is weak, you send a senior operator instead.
*Real explanation* (Ali's OK S-U1–S-U5, 2026-12-06):
- **S-U1:** the **Strength tests** screen: Maths, Egyptian Arabic, Documents, Coding, Crane work × levels 1 (easy) to 5 (very hard), the share right **with tools**.
- **S-U2:** below 70 % is coral, and that is where the chat's coral line suggests **Ask Claude** (Lesson 55). It uses only a **real** run, never the example numbers.
- **S-U3:** **Run again** (≈ 40 min, asks first, Stop any time; the chat waits meanwhile) and a 🔔 reminder when the models or the app changed since the last run.
- **S-U4:** **Compare models**: each model, with tools · without tools.
- **S-U5:** the questions are made new each run from random parts, like our 10,000-case tests (100 questions, each asked with and without tools = 200 answers). The numbers on the screen are **examples until the first real run on the PX13**, and the screen says so.

**2. The key code** (`app/engine/src/strength.rs`, `grade`):
```rust
let marked = final_part(answer);                 // the text after "Answer:" / "الإجابة:" if there is one
let given = signed_numbers(marked.unwrap_or(answer)); // "−3", "١٬٧٠٠", "6,350.00" → "-3", "1700", "6350"
let kept = if marked.is_some() { /* drop numbers copied from the question */ } else { all };
let k = q.numbers.len();                          // how many results (x and y = 2)
for g in &kept[kept.len() - k..] {                // the LAST k numbers must be exactly the results,
    match want.iter().position(|e| same(e, g)) {  // each counted once (x = 9, y = 9 needs two nines)
        Some(i) => { want.remove(i); } None => return false }
}
```
- The model answers (AI1); **code grades**. "Maybe 33? No wait, 43" is wrong, even though 33 appears.
- The Arabic area must also answer **in Arabic** (half the letters or more).

**3. Safety.**
- The tests run on a **separate chat desk** with only the maths and code tools, **no internet**, its own work folder: your chats, memory, files and corrections are never touched.
- The chat says "the strength test is running" instead of waiting silently; Stop keeps only what was really asked (nothing is invented).
- Results are saved like the other stores (`.tmp` + `.bak`), last 10 runs, and in the backups.
- Example numbers are marked on the screen and never used to decide anything.

**4. How it looks.** `docs/img/strength_example_*` (the mock-up's table), `strength_ask_*` (asks first), `strength_running_*` (progress + Stop), `strength_run_*` (after a run: reminder, Compare models), `strength_without_*` (without tools). Light + dark, 1280 + 390.
```
[Run again] ─▶ asks first ─▶ 100 new questions ─▶ each asked with tools and without
   ─▶ code grades every answer ─▶ table (coral < 70 %) ─▶ the chat's "Ask Claude?" uses it
```

**5. What the tests found.**
- The grader had **four real holes**, each found by the 10,000-case generator: a change of mind to a number from the question passed; "x = 9" passed for x = 9, y = 9; "Maybe 7, 6? No wait, it is 7" passed; "it is −9" was read as 9. All fixed.
- The **second calculation** (a separate Python script that works every answer out again from the question text, and really runs the coding questions) found a real bug in my question maker: "0.10 t of rigging" was added as 1 t. Fixed; now 2,500 questions, 0 different.
- The screen's area/level guess (which cell a chat question belongs to) first put Arabic crane questions under Crane work and read words *inside* a document as the question: fixed. Said openly: the guess is now 250/250 on the generator's own questions, which it was tuned on; real chat questions will be rougher. It only decides whether the coral hint shows.
- Grader: 10,000 HARD right answers + 32,319 wrong ones: **0 wrong, 67.9 % shapes**; held-out 7,500: 0. Proven to fail with each rule off (94, 15, 1,986, 3 wrong). Runner: 10,100 answers through the tables, exact (fails with tools/without mixed up). Said openly: two generator fixes (a near miss equal to the other result; English digits expected on Arabic screens in the R test).
- **Not measured yet:** the real models' scores. Those come from the first run on the PX13.

**6. Practice task.** Your Coding row shows 61 % at level 4. You ask the chat: "What does this print? def f(n): return n if n < 2 else f(n-1)+f(n-2); print(f(20))". Will the coral "Ask Claude?" line show? (Yes once a real run exists: the guess says Coding, level 4 (it has `def`), and 61 % < 70 %. Before the first real run: no, because example numbers never decide anything.)

**7. New terms.**
| English | Egyptian Arabic | Meaning |
|---|---|---|
| benchmark / strength test | اختبار قوة | many questions with known answers to measure a model |
| grader | المصحّح | code that marks each answer right or wrong |
| pass rate | نسبة النجاح | the share of answers that were right |
| held-out set | أسئلة محجوزة | new questions kept aside, used only after the fixes |
| oracle | مرجع الحساب | a second, separate way to work out the right answer |

## Lesson 58 — The first-run wizard: check the laptop, then fetch the models (أول تشغيل: نفحص اللابتوب، وبعدين نجيب الموديلات)

**1. What we built and why.**
*Everyday analogy:* before a crane goes to a site, the yard checks it: oil, hydraulic pressure, the load chart. If the pressure is set too low, the mechanic doesn't guess; he shows the operator exactly which valve to turn, then measures again. Only then does the crane drive out, the small truck with the tools first, the big counterweights after.
*Real explanation* (Ali's OK W-U1–W-U5, 2026-12-06):
- **W-U1:** the first time the app opens, 3 screens: **Welcome** (English / عربي, your name) → **Laptop check** (memory, graphics, GPU memory, free disk, read from Windows) → **Your AI models**.
- **W-U2:** GPU memory is a Windows/MyASUS setting the app can't change. When it is too low, the app guides you **one step at a time** (Start → MyASUS → Device Settings → General → Power & Performance → "Memory Allocated to GPU" → 64 GB → restart; the path from ASUS's own help page. The first version said "Customization": wrong, fixed the same day, and a test now stops it coming back), then **Check again** reads it afresh.
- **W-U3:** sizes and licences are shown first; **nothing downloads before you tap**; downloads resume and every file is checked (the same Models desk as the Models screen).
- **W-U4:** the **Arabic model first** (so you can chat in about 15 min on a 200 Mbit/s line), then the big brain in the background.
- **W-U5:** **Settings → Open the setup wizard again**.

**2. The key code** (`app/engine/src/hardware.rs`, `check`):
```rust
let judge = |have: Option<u64>, want: u64| match have {
    None => "unknown",                         // Windows didn't say: shown as "Not known", never guessed
    Some(h) if h * 100 >= want * 98 => "ok",   // 2 % slack: Windows reports 63.9 GB for a 64 GB setting
    Some(_) => "low",
};
Row { key: "gpu_mem", mb: hw.gpu_mb, state: judge(hw.gpu_mb, need.gpu_mb), .. }
// disk: room for what is still to come + 10 %
Need { ram_mb: 96 * 1024, gpu_mb: GPU_TARGET_GB * 1024, disk_mb: left + left / 10 }
```
- Windows says the numbers (installed memory; the graphics card's name and memory from the "Display adapters" list); **code** decides ok / low.
- `GPU_TARGET_GB = 64` lives in one place; the guide's "choose 64 GB" comes from it.
- The queue (`wizard::run_queue`) starts one model, waits until it has **arrived and been checked**, then starts the next; it stops at the first failure.

**3. Safety.**
- Nothing is downloaded, changed or sent by itself: the download needs your tap, Pause stops it, and Continue resumes from the saved part.
- The app never touches the Windows/BIOS setting; it only reads it and guides you.
- Your name stays on this laptop (`settings/wizard.json`, in the backups, `.tmp` + `.bak`); it is cut to 60 characters and extra spaces are removed, nothing else.
- Every downloaded file is checked (size + SHA-256) before it is used; a damaged file is thrown away.

**4. How it looks.** `docs/img/wizard_1welcome_*`, `wizard_2check_*` (4 GB ⚠ and the guide), `wizard_2step1_*` (one step at a time), `wizard_2fixed_*` (after Check again: 63.9 GB ✓), `wizard_3models_*` (before the tap), `wizard_3downloading_*` (Arabic first), `wizard_settings_*`. Light + dark, 1280 + 390.
```
Welcome ─▶ Laptop check ─(GPU low)─▶ guide step 1…4 ─▶ restart ─▶ Check again ✓
        ─▶ Your AI models ─(tap Download)─▶ Jais-3 ✓ ─▶ big brain (background) ─▶ Start chatting
```

**5. What the tests found.**
- Laptop check: **10,000 HARD laptops** (not known, exactly at the line, a hair under, 0 MB, huge and tiny disks) against a second calculation in bytes: **0 wrong, 76.7 % shapes**; held-out 7,500: 0. Four deliberate bugs (slack 97 %, disk `>` instead of `>=`, 5 % margin, "not known" shown as low) were each caught (1,610 / 1,972 / 1,968 / 2,093 wrong).
- Wizard lines: **10,000 HARD cases**: 0 wrong, 90.8 % shapes; held-out 7,500: 0. Eight deliberate bugs all caught. Two of them were **not** caught at first (a leftover time on a *paused* download; "Needs 64 GB" instead of "Needs 64 GB free" on the disk line), so the generator got those cases. Said openly: my first test expected short names that broke my own rule ("Mistral-7B" → "Mistral", because 7B is a size), and the shape key was widened with the model's name and the queue state (5,041 → 9,076).
- The queue, with a stand-in internet: one after the other; already-installed models skipped; a damaged first file stops the queue (the brain never starts); Pause keeps the part.
- Clippy suggested `any()` for "pause every model", but that stops at the first one, so the second download would keep going. Written as a plain loop instead.
- Said openly, the numbers differ from the mock-up: the real list's sizes are Jais-3 **20.8 GB**, big brain **62.7 GB**, total **83.5 GB** (the mock-up said 22.4 / 63.4 / 85.8; the app counts 1 GB = 1024 MB like the Models screen), and the big brain's licence is **Qwen Community 1.0** (shown with its note), not Apache-2.0.
- **Not measured yet:** the real readings on the PX13's Windows (memory, the Radeon's GPU memory, the disk) and the real installer's first run.

**6. Practice task.** Windows reports GPU memory as 62,000 MB. Does the wizard say ✓ or ⚠? (Target 64 × 1024 = 65,536 MB; 98 % of that is 64,225 MB; 62,000 is below, so ⚠ and the guide shows.)

**7. New terms.**
| English | Egyptian Arabic | Meaning |
|---|---|---|
| first-run wizard | معالج أول تشغيل | screens that set the app up the first time |
| GPU memory (VRAM) | ذاكرة كارت الشاشة | memory set aside for the graphics chip, where the models run |
| registry | الريجستري | Windows' own settings book, where it writes the graphics card's details |
| download queue | طابور التحميل | files fetched one after the other, in order |
| tolerance | هامش السماح | how far under the line still counts as OK |

## Lesson 59 — A stronger brain that fits, and "the big brain thinks, Jais writes" (موديل أقوى بيكفّي، و"العقل الكبير يفكّر، وجيس يكتب")

**1. What we built and why.**
*Everyday analogy:* a big quotation for a client. The chief engineer works out the numbers (crane size, days, VAT, discount) on his calculator. Then the office secretary, who writes the best Egyptian Arabic, writes the letter to the client **from the engineer's sheet**. Before it goes out, the accountant checks that every number in the letter is exactly the number on the sheet. If the secretary rounded one, it goes back to her once with "this number is wrong". If it is still wrong, the engineer's own sheet is sent instead.
*Real explanation* (Ali's picks B3 + B3-U3 + T2, 2026-12-06):
- **B3:** the big brain is now the **3.5-bit IQ3_S** version of Qwen3.8-Flash-Next (78.7 GB; test average 93.3 vs 89.1 for the old 2-bit Q2_0). Its second file (26.8 GB) is one big **lookup table**. The engine keeps it in normal memory (`override-tensor = per_layer_token_embd=CPU`), so only **51.9 GB** goes on the GPU. That fits in the 64 GB you set in MyASUS.
- **B3-U3:** at 64 GB the brain (51.9) and Jais (20.8) don't fit together, so they **take turns by themselves**. The memory planner now plans with the GPU memory Windows reports (64 GB now, 96 GB later: then both stay loaded with no change). The brain is no longer "pinned" (a pinned model can never be unloaded, so it would keep Jais out).
- **T2:** an Egyptian Arabic question now has **two steps**: 🔀 Step 1, the big brain works it out (tools, code's checks), with its work shown under the line; 🔀 Step 2, Jais writes the reply in Egyptian Arabic from that work; **code checks every number**. Your own model pick still wins (then one model answers).

**2. The key code** (`app/engine/src/two_step.rs`, `check`):
```rust
let got: Vec<String> = numbers(reply).into_iter().map(|n| n.plain).collect(); // "٩٬٨٣٤٫٢٣" → "9834.23"
for n in numbers(&result_part(work)) {            // the brain's RESULT line
    if !got.contains(&n.plain) { c.missing.push(n.shown); }   // Jais lost a result number
}
let k = known(&[question, work]);                // every number Ali wrote or the brain worked out
for n in numbers(reply) {
    if !k.contains(&n.plain) { c.new.push(n.shown); }        // Jais changed, rounded or added one
}
```
- `numbers`/`plain` are the app's one shared number reader (the web check uses it too): Arabic and Persian digits, ٫ ٬ and commas, trailing zeros.
- On a mismatch `fix_message` tells Jais the exact numbers (once); still wrong → the brain's own answer, and the screen says so.
- B3-U2 (`catalog::router_presets`): one section per installed model in the engine's preset file: its own file (part 1), its vision file, and its `engine` settings from the model list.

**3. Safety.**
- **Money numbers:** Jais can never round 9,834.23 to 9,834 unnoticed. Code compares every number, and a wrong reply never stays on screen.
- **Your pick wins:** if you choose a model, it answers alone.
- **Engine file:** a value with `;` or `#` would be cut by llama.cpp's reader (found in its source), so such a path is left out (the engine still finds the files in the model's folder). A model list can't set the engine's own settings (model, port, host…); a test of 10,000 broken lists checks that.
- **Old files:** the preset names the exact files, so an old 2-bit file left in the brain's folder can never be loaded by mistake. Nothing is deleted without your yes.
- **Memory:** the plan uses the GPU memory Windows reports. If it can't be read, the app uses 64 GB, never a bigger guess (too big a plan makes a load fail halfway).

**4. How it looks.** `docs/img/t2_light_1280.png`, `t2_dark_1280.png`, `t2_light_390.png`, `t2_dark_390.png` (your Al-Sayer quote: step 1, the brain's working, step 2 · switched in 6.1 s (example), Jais's reply in Egyptian Arabic).
```
Ali (Egyptian) ─▶ 🔀 Step 1: big brain works it out (tools, code checks) ── RESULT: 9,834.23 · 8,850.80 · 983.43
               ─▶ (switch: brain out, Jais in — 64 GB only)
               ─▶ 🔀 Step 2: Jais writes in Egyptian Arabic ─▶ code: every number kept? ─ yes ─▶ shown
                                                                        └ no ─▶ told once ─▶ fixed ✓ / brain's own answer ⚠
```

**5. What the tests found.**
- T2 number check: **10,000 HARD** replies (Arabic/Persian digits, ٫ ٬, thousands commas, decimal commas, direction marks, emoji, line breaks; correct, dropped, changed, rounded, added) against a separate calculation: **0 wrong, 83 % shapes**; held-out 10,000: 0. **Bug found:** the check counted the pieces of a decimal (726.45 → "45") as known numbers, so a new "45" slipped through. Now only real dates give their parts. 5 deliberate bugs, all caught.
- Screen lines: 10,000 HARD event orders: **0 wrong, 83.4 % shapes**; held-out 7,500: 0. **Found:** the RESULT marker showed when the brain wrote it mid-line (fixed in Rust and on screen); the switch time was said twice (step line + the line under the answer: fixed, test added). One deliberate bug survived at first because "Jais came in but gave no answer" was missing from the generator; added, now all 5 caught.
- Engine preset file: 10,000 random folders (some installed, half-installed, out-of-order parts, paths with `#`, `;`, Arabic, spaces, old 2-bit files) read back with a second reader that follows llama.cpp's own rules: 0 wrong. 4 deliberate bugs caught. Said openly: my first test used the code's own "safe" check (a bug there would fool both), and my first mutation script had a quoting error. Both fixed.
- Model list: 10,000 + 10,000 held-out broken lists (4 new kinds for the engine settings) all right.
- Chat with a pretend engine: Jais keeps the numbers → shown; rounds them → told once → fixed; still wrong → the brain's answer; can't load → the brain's answer; a saved chat keeps both steps.
- Said openly: the wizard's total is **99.6 GB** (exact bytes / 2^30 = 99.55), not the 99.5 the combined page said (I added rounded parts there). One vitest run timed out at 5 s while the Rust tests ran at the same time; the limit is now 30 s in one place (the checks are unchanged).
- **Not measured yet (needs the PX13):** the IQ3_S speed, that the lookup table really stays off the GPU, the real switch times (~10 s?), and Jais's real pass rate on the number check.

**6. Practice task.** The brain's RESULT line says "total 12,450.00 EGP; deposit 3,112.50". Jais writes "الإجمالي ١٢٤٥٠ جنيه والعربون ٣١١٢٫٥". Does code accept it? (Yes: ١٢٤٥٠ = 12450 and ٣١١٢٫٥ = 3112.50 in plain form; nothing missing, nothing new.)

**7. New terms.**
| English | Egyptian Arabic | Meaning |
|---|---|---|
| quantization (3.5-bit) | ضغط الموديل | storing the model's numbers in fewer bits so it fits; less squeezed = smarter |
| lookup table (embedding) | جدول البحث | a big table the model reads a few rows from per word; it can live in normal memory |
| preset file | ملف الإعدادات المسبقة | the engine's per-model settings file |
| two-step answer | إجابة على خطوتين | one model thinks, another writes |
| unpinned | مش مثبّت | a model the memory plan may unload to make room |

## Lesson 60 — An old copy is moved aside, never deleted, never in the way (النسخة القديمة بتتنقل على جنب، مش بتتمسح، ومش بتعطّل)

**1. What we built and why.**
*Everyday analogy:* a new crane arrives at the yard, but the old one is parked in its bay. A careless driver would either refuse to park the new crane ("bay taken") or scrap the old one. A good yard manager moves the old crane to the side yard, parks the new one, and writes in the logbook "old crane moved to the side yard (46 tons), nothing scrapped".
*Real explanation:* B3 changed the brain's files (2-bit Q2_0 → 3.5-bit IQ3_S) but kept its name `brain`. If your PX13 already has the old brain folder, or a half download of its old files, the app would have:
- counted the old half file as progress (the new brain showed "Paused" at a fake size: **real bug, found by the new test**);
- downloaded all 78.7 GB, then refused to move it in ("already in the models folder").
Now the app moves the older files to an `old_models` folder **beside** the models folder (the engine never looks there), before the download and before the move-in, and writes it in "What the app decided" with the size. Nothing is deleted.

**2. The key code** (`app/engine/src/catalog.rs`, `move_in`):
```rust
if is_installed(model, models_dir) { return Err(/* already there */) }  // today's copy is never replaced
let kept = if std::fs::symlink_metadata(&to).is_ok() {                 // something else in the model's bay?
    set_aside(&model.id, std::slice::from_ref(&to), old, stamp)?       // → old_models/brain-<time>/brain
} else { None };
std::fs::rename(&from, &to)?;                                          // the new copy moves in, in one step
Ok(MovedIn { to, kept })                                               // the screen logs kept.bytes
```
- `stray_files`: a file in the download folder that is not one of today's files (or its `.part`) is an older version's.
- `set_aside`: a new folder each time (`-2`, `-3`… if the name is taken), names kept, sizes counted.
- `partial_bytes` (desktop): progress counts only today's files.

**3. Safety.**
- **Your data:** nothing is deleted. A move is a rename on the same disk (instant, no copy). If a move fails (e.g. Windows says a file is in use), everything stays where it was and the screen says "close the app, open it again, then press Retry".
- **Disk space:** the old copy still uses space in `old_models`. Freeing it will be your choice (with a "move to Recycle Bin?" question first); that button is not built yet.
- **Wrong model loaded:** old files are outside the models folder, so the engine can never load them by mistake.

**4. How it looks.** One new line in "What the app decided" (Models screen). 62.7 GB is the old 2-bit brain's real size from the old list:
```
00:01  Kept an older version of Qwen3.8-Flash-Next … (2 GB) aside in the old_models folder. Nothing was deleted.   ← a half download (example size)
00:01  Started downloading Qwen3.8-Flash-Next …
…      Kept an older version of … (62.7 GB) aside in the old_models folder. Nothing was deleted.
…      … arrived and was checked (SHA-256).
…      Restarted the engine so it sees …
Super App data/
├── downloads/brain/      today's files + .part only
├── models/brain/         the new 3.5-bit brain (the engine reads here)
└── old_models/brain-1796601895/brain/   the old 2-bit brain, kept
```

**5. What the tests found.**
- Move-in: **10,000** random folders (nothing / empty folder / older version with other names / older version with today's names but other sizes / today's copy already there; complete or broken downloads; a stray file; an earlier kept folder with the same name): 20 situations reached, **every byte still exists after every case**, the old copy is kept byte for byte, today's copy is never replaced.
- Old files in the download folder: **10,000** cases on the real model list (today's files, `.part`, `.part.part`, old 2-bit names, a leading space, CAPITALS, notes.txt) against a second calculation: 0 wrong, 110 shapes.
- 4 deliberate bugs (`.part` counted as old, reuse a taken folder, wrong size, replace an installed copy): **all caught** (the folder one makes the test hang, which also fails it).
- Desktop: an old brain in both folders → the new one downloads, arrives and loads; both old files kept; the log says so. **Bug found:** the old half file showed as "Paused" (fixed in `partial_bytes`, the one shared place).
- Said openly: two mistakes in my own tests: my generator marked a file whose name did not change as "old", and I expected the wrong log order. Both were fixed in the test, not in the code. My mutation script also ran while the desktop test was being built, so one desktop run saw a broken engine (it looked like a hang). Re-run cleanly after the script finished: pass.

**6. Practice task.** The download folder `downloads/jais/` holds `Jais-Q4_K_M.gguf.part` (today's file) and `Jais-Q3_K_M.gguf` (old). Which one is moved to `old_models`, and how much "progress" does the screen show? (Only the Q3 file is moved; progress counts only the Q4 `.part`.)

**7. New terms.**
| English | Egyptian Arabic | Meaning |
|---|---|---|
| set aside | نحطّه على جنب | move to a kept folder, nothing deleted |
| stray file | ملف غريب | a file that is not one of today's model files |
| rename (move) | نقل بتغيير الاسم | moves a file on the same disk instantly, no copy |
| version | إصدار / نسخة | the same model in another size or format |

## Lesson 61 — Kept copies of the libraries we rely on (نسخة محفوظة من المكتبات اللي بنعتمد عليها)

**1. What we built and why.**
*Everyday analogy:* your cranes need a special spare part from one supplier. If that supplier closes, the cranes stop. So you keep one spare part in your own store, with its invoice and warranty papers, and you check its serial number when it arrives.
*Real explanation:* the app's PDF work uses two free libraries: **pypdf** (merge, split, fill your PDFs) and **pypdfium2** (turns PDF pages into pictures so code and AI can check them). Until now the app downloaded them from PyPI (Python's package store / مخزن باكدجات بايثون) when it was built. Now an exact copy of each is kept inside our project (`app/sidecar/vendor/python/`), with their licence files and a checksum list. If PyPI or GitHub ever lose them, the app still builds.

**2. The key code** (`app/sidecar/files/test_vendor.py`):
```python
for name, h in sums().items():                          # every line of SHA256SUMS
    assert hashlib.sha256((VEND / name).read_bytes()).hexdigest() == h, name   # the copy is byte-exact
m = re.search(rf"^{pkg}==([0-9.]+)", req, re.M)       # the version requirements.txt pins…
assert have, f"{pkg} {m.group(1)} has no kept copy"     # …must be the version we kept
assert (base / "LICENSES/BSD-3-Clause.txt").is_file()   # the licence papers are kept too
```
- Install from the copies only, no internet: `pip install --no-index --find-links app/sidecar/vendor/python pypdf==6.17.0 pypdfium2==5.14.0`.

**3. Safety.**
- **Tampering:** all four files match the SHA-256 that PyPI publishes. The test fails if one byte changes.
- **Licences (money):** pypdf is BSD-3-Clause; pypdfium2 is BSD-3-Clause or Apache-2.0; PDFium inside is BSD-3-Clause. The parts built into PDFium (FreeType, ICU, libpng, zlib…) all allow selling the app. The only GPL text is in ICU's notes about build-script macros, which are not in the shipped library. This was checked by reading the files.
- **Drift:** if someone raises a version in `requirements.txt` without keeping the new copy, the test fails.

**4. How it looks.**
```
app/sidecar/vendor/python/
├── pypdf-6.17.0-py3-none-any.whl                  0.4 MB  (BSD-3)
├── pypdfium2-5.14.0-py3-none-win_amd64.whl        3.9 MB  (for the PX13)
├── pypdfium2-5.14.0-…manylinux…x86_64.whl         3.8 MB  (tests here / CI)
├── pypdfium2-5.14.0.tar.gz                        0.4 MB  (its source)
├── SHA256SUMS  ·  README.md
└── licenses/   pypdf + pypdfium2 + every part inside PDFium
```

**5. What the tests found.**
- 3 checks (checksums, versions, licences) pass. 3 deliberate breaks, all caught: one extra byte in a copy, a version raised in requirements.txt, a licence file removed.
- A fresh Python environment installed both libraries **from the copies only** (no internet). The app's PDF tests (your own PDFs: merge/split/fill; page pictures) then ran on them: **5 of 5 passed** (3 min 46 s).
- Said openly: the first install did nothing, because the machine already had both libraries. Forcing a fresh install from the copies fixed that, and then both loaded from the copies.

**6. Practice task.** Open `app/sidecar/vendor/python/SHA256SUMS` and run `sha256sum pypdf-6.17.0-py3-none-any.whl` in that folder. Do the two numbers match? What would it mean if they didn't?

**7. New terms.**
| English | Egyptian Arabic | Meaning |
|---|---|---|
| vendored copy | نسخة محفوظة عندنا | a library's exact files kept inside our project |
| wheel (.whl) | ملف تثبيت بايثون | a ready-to-install Python package |
| checksum (SHA-256) | بصمة الملف | a fingerprint that changes if one byte changes |
| licence | الرخصة | the rules for using someone else's code |
| PyPI | مخزن بايثون | the public store of Python packages |

## Lesson 62 — Python packed inside the app (بايثون جوّه البرنامج نفسه)

**1. What we built and why.**
*Everyday analogy:* a crane that needs a fuel truck on site before it can start is a weak crane. Better: the crane carries its own tank.
*Real explanation:* the maths solver, the PDF helpers and the code box are written in Python. Before, the PX13 needed Python installed separately: an external app, which breaks Ali's rule "everything inside the Super App". Now `scripts/pack_python_windows.py` builds a folder `python/` (Python 3.13.17 for Windows + every library the helpers need) and `sidecar/` (the helpers), and the installer ships both. The app looks for `<app folder>/python/python.exe` first (`code_tool::python_for`).

**2. The key code** (`scripts/pack_python_windows.py`):
```python
def fetch(name, url, check, cache, offline):           # every file comes from the lock only
    for d in [cache, SIDECAR / "vendor" / "python"]:     # 1st the cache, 2nd our kept copies
        if (d / name).is_file() and check(d / name):     # …and only if its fingerprint matches
            return d / name
    ...download...; if not check(part): refuse           # 3rd the internet, checked the same way
def safe_target(base, member):                          # a zip can't write outside the folder
    if p.is_absolute() or ".." in p.parts: raise PackError("unsafe path")
```
- `python-windows.lock.json` pins Python (SHA-512 from NuGet's catalog) and 14 Windows libraries (SHA-256 from PyPI).
- `check()` re-reads every library's RECORD list: every file it names must be in the folder; pip and test files must not be.

**3. Safety.**
- **Tampering:** a file whose fingerprint differs from the lock is refused, never used.
- **Planted archives:** paths with `..`, `/` or `C:` are refused (tested).
- **Licences:** Python is PSF-2.0; the 14 libraries are BSD/MIT/Apache/PSF/HPND: all allow selling the app.
- **Nothing installs at run time:** pip is left out on purpose.

**4. How it looks.**
```
Super App\
├── superapp.exe
├── python\   python.exe · python313.dll · Lib\site-packages\ (sympy, pypdf, pypdfium2, Pillow, …)   111 MB
└── sidecar\  maths\ · files\ · codebox\                                                          1.1 MB
```

**5. What the tests found.** 6 tests in `scripts/test_pack_python_windows.py` (500 random libraries: every file ends up exactly once with its bytes). One deliberate bug survived at first (the packer copied the whole package, not just its `tools/` folder). A check of the exact top-level listing was added and now catches it. Two real problems were found and fixed: two missing libraries (`typing_extensions`, `charset-normalizer`), and sympy's manual page broke the packer. **Not tested here:** running the Windows `python.exe`, because Wine crashes in this sandbox. A step in the Windows build does that run, and it waits for Ali's "OK build".

**6. Practice task.** Open `app/sidecar/python-windows.lock.json` and find Pillow. Why is its version 13.0.0 and not the 13.0.0.post1 in requirements.txt? (Hint: the note in the lock.)

**7. New terms.**
| English | Egyptian Arabic | Meaning |
|---|---|---|
| embedded Python | بايثون جوّه البرنامج | Python shipped inside the app folder |
| lock file | ملف التثبيت | the exact list of files + fingerprints |
| NuGet | مخزن باكدجات ويندوز | where the official Windows Python package is published |
| RECORD | قايمة ملفات المكتبة | the list of every file a library installs |

## Lesson 63 — The router's manager (مدير التوزيع)

**1. What we built and why.**
*Everyday analogy:* the receptionist sends most visitors to the right office in one second. When a visitor's question is unclear, she asks the manager who is already in the room. She never calls someone in from home just for that.
*Real explanation:* code's job finder (`jobs::detect`) answers in under a millisecond and says when it isn't sure. Only then, the model that is **already loaded** is asked for one word: General, EgyptianArabic, Coding, Search or Photos. Code accepts the answer only if exactly one known name is in it. The meaning model is never asked, and no model is loaded just for this (a switch costs ~10 s). If the manager takes longer than 4 s, code's own guess is used.

**2. The key code** (`app/engine/src/manager.rs`):
```rust
pub fn decide(code: &Detected, manager: Option<Job>) -> (Job, &'static str) {
    if code.sure { return (code.job, "code"); }       // code is sure: no model asked
    match manager {
        Some(j) => (j, "manager"),                    // the loaded model gave one clear name
        None => (code.job, "code_guess"),             // two names, a cut word, too slow → code's guess
    }
}
```
- `parse` ignores a `<think>…</think>` part, splits on everything that isn't a letter, and needs exactly one name.

**3. Safety.** Ali's words go only to the model already running on his laptop (nothing leaves the PX13). The wait is capped (4 s, 24 tokens) and Stop cancels it. "What happened" logs who decided.

**4. How it looks.** In "What happened": *"Code wasn't sure what kind of question it was, so Qwen3.8 looked at it: Egyptian Arabic."*

**5. What the tests found.**
- 10,000 HARD answers (thinking parts, emoji, direction marks, Arabic, cut-off names, two names): 0 wrong, 83 % different shapes. Held-out set: 0 wrong. 4 of 4 deliberate bugs caught.
- Real bugs fixed: "The job is General" wasn't read, because spaces were kept inside words. The 4 s limit didn't work before the first word arrived; the request now runs in its own thread.
- Said openly: 290 early "wrong" cases came from the generator gluing the name to the next word, which a model never does. That was fixed in the generator.
- The real models' pass rate needs the PX13.

**6. Practice task.** What does `parse("Coding or Search")` return, and why is that the safe answer?

**7. New terms.**
| English | Egyptian Arabic | Meaning |
|---|---|---|
| router | الموزّع | picks which model answers |
| timeout | مهلة | the longest we wait |
| thread | خيط شغل | a second line of work running at the same time |

## Lesson 64 — Order anything + the Organizer chat (اطلب أي حاجة + شات المنظّم)

**1. What we built and why.**
*Everyday analogy:* in the office you say "open the Grove file" or "put this folder with the Adrighem papers", and your assistant just does it, then tells you "done, it's here". For "throw this away", she asks first.
*Real explanation:* the type box on every screen, the Chat's own box and the Organizer understand clear orders: open a screen or a project, open / rename / move a chat into a project, delete a chat (asks first), "what's waiting?". Anything that isn't clearly an order is a question and goes to the Chat as before. The **Organizer** chat is pinned at the top of Chat. Each thing it does is a line with an **Open** button. Project pages now list their chats instead of "Coming later".

**2. The key code** (`app/desktop/src/orders.ts`, the one shared place):
```ts
const op = after(words, OPEN);                 // "open", "افتح", "وديني على"…
if (op) {
  const chatRest = after(strip(op), CHAT_WORD); // "open chat …" → a saved chat by name
  if (chatRest?.length) return chatOrder(chatRest.join(" "), chats, (r) => ({ kind: "openChat", id: r.id, title: r.title }));
  const t = place(strip(op));                   // else a known screen or project, nothing else
  return t ? { kind: "go", target: t } : null;  // "open source models?" → null → the Chat answers
}
```
- `clean()` makes أ/إ/آ → ا, ة → ه, ى → ي, Arabic digits → 0–9, and removes invisible marks. Ali's own words are still shown as he typed them.
- Rust: `ChatDesk::rename` and `move_to` both go through one `change()`, which refuses while that chat is answering.

**3. Safety.**
- Delete always asks (Move to trash / Don't), and a copy stays in the trash folder.
- Send, pay and install are never done from here. The Organizer says so and points to the screen that asks first.
- A rename that would show nothing (only spaces or invisible characters) is refused (`clean_title`).
- The Organizer's lines are kept in this browser only (localStorage, in try/catch). Nothing is sent anywhere.

**4. How it looks.** `docs/img/organizer_light_1280.png`, `organizer_dark_390.png`, `project_dark_1280.png`.

**5. What the tests found.**
- Order reader: 10,000 HARD (English, Egyptian and formal Arabic, tatweel, direction marks, line breaks, emoji, upper case): 0 wrong, 90.3 % shapes. Held-out set: 0 wrong. 8 deliberate bugs caught.
- Real bugs found by the tests and the screenshots:
  1. A chat title holding "to" ("Letter to the port") was cut in the wrong place when renamed. Now the cut whose left part is a whole chat title wins.
  2. "What's waiting" said the engine needed Ali while it was fine. The engine says "ready", not "running". Now only gave up / stopped / not installed count, with a test for every state.
  3. On the phone, the "Which one?" card was squeezed by an older `.pick` style. The Organizer's lines now have their own class names.
- Rust: rename/move 3 tests + `clean_title` 10,000 HARD 0 wrong.
- Said openly: one deliberate bug survived because a step was dead code. It was removed, not hidden.

**6. Practice task.** Type in the box on the All screen: `move chat <one of your chats> to study`, then open the Study project. Is it there? Then try `امسح الشات <name>` and press **Don't**.

**7. New terms.**
| English | Egyptian Arabic | Meaning |
|---|---|---|
| order / command | أمر | words that ask the app to do something |
| parser | قارئ الأوامر | code that reads words into an exact order |
| project | مشروع | a group of chats about one thing (Adrighem, Study…) |
| localStorage | ذاكرة المتصفح | small notes the app keeps on this laptop only |

## Lesson 65 — The command bar, Ctrl K (شريط الأوامر)

**1. What we built and why.**
*Everyday analogy:* instead of walking through the whole office to find a file, you say its first letters to the clerk and he hands it to you.
*Real explanation:* Ctrl K on any screen (or a click on "Search everything") opens the command bar from the approved mock-up. It lists every screen, project and saved chat. Typing filters it in any spelling ("mod" → Models, "الم" → Study and Models, "الخ" → "خطة المذاكرة"). Enter opens the chosen one. Words that match nothing, like "open settings" or "move chat … to Study", go to the order reader. Anything else is asked in the Chat. On the Chat page, Ctrl K still jumps to "Search chats", as built in Lesson 20.

**2. The key code** (`app/desktop/src/paletteItems.ts` (was `palette.ts`; renamed: Windows saw it as `Palette.tsx`)):
```ts
const forms = (w: string) => (/^ال./.test(w) ? [w, w.slice(2)] : [w]);     // "ال" is optional…
return all.filter((it) => {
  const have = it.words.split(" ").flatMap(forms);                          // …on the item's words
  return want.every((w) => forms(w).some((f) => have.some((h) => h.startsWith(f))));  // …and on Ali's
});
```

**3. Safety.** It only opens things. Orders go through the same reader as the type box, so delete still asks, and send/pay/install are never done.

**4. How it looks.** `docs/img/palette_light_390.png` (and dark, 1280).

**5. What the tests found.** 10,000 HARD searches: 0 wrong, 72.7 % shapes. Held-out set: 0 wrong. 4 of 4 deliberate bugs caught.
- Real bug: "الخ" (the start of typing "الخطة") found nothing. Fixed.
- Said openly, fixed in the generator: it once put an invisible mark *instead of* a space, which glues two words together. Nobody types that.

**6. Practice task.** Press Ctrl K and type `set`. What comes up? Now type `open settings` and press Enter. What happened differently?

**7. New terms.**
| English | Egyptian Arabic | Meaning |
|---|---|---|
| command bar / palette | شريط الأوامر | the Ctrl K box that finds and opens anything |
| shortcut | اختصار | a key combination that does something at once |
| prefix | أول الكلمة | the first letters of a word |

## Lesson 66 — A library that answers with the book and the page (مكتبة بتجاوب بالكتاب والصفحة)

**1. What we built and why.**
*Everyday analogy:* a good librarian (أمين مكتبة) doesn't just say "the answer is X". She says "it's in this book, page 42", opens the page, and puts her finger on the line. If she can't find the line, she says so.
*Real explanation:* Phase 2, item 1, the engine only (`app/sidecar/library/library.py`); the screens wait for your pick from the mock-ups. Each library (History, Fiqh, Crane manuals…) is its own folder with one database file (قاعدة بيانات, SQLite). Adding a book reads it **page by page** and keeps each page's text. The question is matched with the pages (FTS5 = full-text search / بحث في النص كله), then code ranks them: rare words count more than common ones ("في", "the"), and words written close together beat the same words scattered over a page. "Each book, then combine" (`by_book`) gives the best passages of *every* book, so a complete answer doesn't miss a book. Finally `check` reads the AI's answer back: every `[Book, p. N]` must be a real page of a real book, every “quote” must be word-for-word on that page, and every number in the sentence must be on the cited page.

**2. The key code** (`library.py`, how Arabic in any spelling is matched):
```python
_TASHKEEL = re.compile("[\u0610-\u061A\u064B-\u065F\u0670\u06D6-\u06ED\u0640]")  # حركات + تطويل
_AR_FOLD = str.maketrans({"أ": "ا", "إ": "ا", "آ": "ا", "ى": "ي", "ة": "ه", "ؤ": "و", "ئ": "ي"})
def fold(s):
    s = clean(s)                                   # NFKC: the PDF's letter shapes (ﺍﻟﺮﺍﻓﻌﺔ) → normal letters
    s = _TASHKEEL.sub("", s).translate(_AR_FOLD)   # one shape per letter, no tashkeel
    return s.translate(_DIGITS).casefold()         # ٣٠٠ → 300, CRANE → crane
def stem(w):                                       # وبالرافعة → رافعه (only if 3+ letters stay)
    for p in _PREFIXES:
        if w.startswith(p) and len(w) - len(p) >= 3:
            return w[len(p):]
```
- `clean` is what the reader sees (used for quotes); `fold` is only for comparing, so a quote's own spelling is never changed.
- The prefix is cut only when 3 letters stay: "الم" stays "الم", it doesn't become "م".

**3. Safety.**
- Your book is never changed or moved: only its text is kept. Its fingerprint (SHA-256) is taken before and after reading; if it changed while being read, it is refused.
- Libraries never mix, and nothing goes on the internet.
- **Remove** takes the book out of the index only; your file stays where it is. (The screen will ask first.)
- The checker never fixes an answer silently: it lists every problem (wrong page, unknown book, quote not on the page, number not on the page), so the AI must correct it or the screen shows a warning.
- Limits: 500 MB a file, 5,000 pages, 500 books per library.

**4. How it looks.** Not built yet: options page `mockups/library_options.html` (L1–L5, C1–C4, B1–B4). You pick, then the screens are built.

**5. What the tests found** (`test_library.py`; libraries of 2–8 Arabic and English books, 1–40 pages, half HARD: tashkeel, أ/إ/آ, ة/ه, Arabic-Indic digits, PDF letter shapes, و/بال in front, plurals, UPPER case, hidden marks; decoy pages with the same words but one missing):
- Find 10,000: right page **first 98.7 %**, in the **first 3: 99.95 %** (5 misses). Held-out 1,000 (never tuned on): 98.5 % / 99.9 %. Honest: the misses are decoys that hold almost the same words.
- Citation check 10,000 + held-out 1,000: **0 wrong**; 4 of 4 deliberate bugs caught. Real PDFs printed by the browser engine (Arabic + English): 38 of 38 facts on the right page first.
- Real bugs found and fixed: the citation checker split "p. 42" as the end of a sentence and lost every citation; "hoses" became "hos"; "luffings" didn't match "luffing"; too few candidate pages were looked at.
- Ranking first used word counts only; a rare-word weight and a "words close together" score raised first place from 97.8 % to 98.7 %.

**6. Practice task.** Put two PDFs in a folder and run:
`echo '{"op":"add","files":["C:/Books/a.pdf","C:/Books/b.pdf"]}' | python -I library.py C:/Lib/Test` then
`echo '{"op":"search","question":"your question"}' | python -I library.py C:/Lib/Test`. Which page came first? Open the PDF at that page: is the answer there?

**7. New terms.**
| English | Egyptian Arabic | Meaning |
|---|---|---|
| index | فهرس | the list of every page's words, made once so finding is fast |
| full-text search (FTS) | بحث في النص كله | finding pages by any word in them |
| citation | استشهاد / مرجع | "Book, p. 42": where a fact came from |
| normalise / fold | توحيد الكتابة | writing every spelling the same way before comparing |
| stem | جذر الكلمة (تقريبي) | the word without ال/و/s, so forms match |
| decoy | طُعم | a page made to look right but wrong, to test the ranking |

## Lesson 67 — Reading Arabic from a PDF the way it's printed, and marking the cited sentence (قراءة العربي من الـPDF زي ما هو مطبوع، وتعليم الجملة)

**1. What we built and why.**
*Everyday analogy:* someone copied a page for you, but for some lines they wrote each word backwards and shuffled the words. You can still find the truth by **looking at the printed page**: where each letter sits tells you the real order.
*Real explanation:* your picks C4 and LIB-U3 need "the real page with the sentence marked". While building that (`op_picture` in `library.py`), the tests found that PDFium (the PDF reader / قارئ الـPDF) hands over Arabic from many PDFs (Chrome and Edge make them like this) **backwards**: المصنف came out as فنصملا, words in a line were mixed up, and one short line was even cut into pieces. That hurt search and the citation check too, not just the marking. So:
- `pdf_page_text` rebuilds every line from **where each letter sits on the page**: pieces on the same line are joined, words are split at real gaps (a space, or a clear gap), and an Arabic line is read right to left while English words and numbers inside it stay left to right ("LTM 1100" stays "LTM 1100").
- A **second reading** (pypdf) is kept for every page. It keeps the letters of each word right even with full tashkeel, where PDFium's letter places are scrambled. Search uses the words of both readings; a quote passes the check only if it is word-for-word in one of them.
- One thing a PDF can't settle: "المدرسة 2,450 crane" and "المدرسة crane 2,450" are drawn **exactly the same**. So the check accepts both orders of that number (`readings`): both are true readings of the page, and nothing else is moved.
- **The page picture** is drawn by PDFium at 144 dpi (a cache in the library's `pages/` folder, never half-written). The cited words get gold boxes, one per line. If the words aren't on the page word for word (the AI reworded them), the shortest stretch holding most of the rare words is marked instead. If fewer than half are there, **nothing is marked**.
- **Never a wrong place:** if the two readings of a page disagree (normal pages agree 100 %, scrambled ones at most 34 %; the line is drawn at 80 %), the page is shown **with no mark** and the screen says so.

**2. The key code** (`library.py`):
```python
xs = sorted(bases, key=lambda c: (c[1] + c[3]) / 2)   # every letter by where it sits, left → right
...
if sum(ar) > sum(latin):                    # a mostly-Arabic line…
    for w, a in list(zip(words_, ar))[::-1]:          # …is read right → left
        if not a: run.append(w); continue             # English / numbers together stay left → right
        seq += run[::-1]; run = []
        seq.append(w[::-1])                           # an Arabic word: its letters right → left
...
unsure = len(a & b) / max(1, len(a | b)) < AGREE   # two readings disagree → no mark at all
```
- Positions are the truth whatever program made the PDF; PDFium's order is kept only *between* lines and blocks, so two-column manuals don't get mixed together.

**3. Safety.**
- The book file is only read. Its fingerprint is checked before drawing; if it was changed or moved since it was added, the picture is refused (`book_changed`), so a page is never shown from a different file.
- A wrong mark would be worse than no mark: the 80 % agreement rule and the "fewer than half the words" rule both lean towards marking nothing.
- The check only accepts readings that come from the page itself, so an invented quote can't pass.

**4. How it looks.** `docs/img/library_page_mark.png`: an Arabic example page drawn by the engine, the cited words marked in gold across a line break, right to left. (The example text was made for the test, not from a real book.)

**5. What the tests found** (`run_picture`, real PDFs printed by the browser engine: Arabic and English, 1–4 pages, font 11–20 px, half HARD, a quarter of the hard Arabic ones fully vowelled; the mark is the fact word-for-word, the fact reworded, or something not on the page). The check is by **position**, apart from the code: every letter of the fact must sit inside a mark, and the marks may hold at most 3 other letters for each fact letter.
- Real bugs found and fixed: Arabic words backwards (search and check too); words in a wrapped line in the wrong order (a real quote was flagged "not on the page"); a line cut into pieces; "القاضي" cut in two after the "ا"; spaces' places thrown away because they have no width; the gap rule measured on a stretched line height.
- Generator fixes, said openly: some "fact" words (outrigger, inspection) were also in the filler text, so the check counted those copies as "not marked". The generator now picks fact words that aren't in the filler. The test's own read-back also had to read PDFium's text both ways.
- Results (final, after `split_lines` + `column_order` + the word-edge exact match, 2026-12-07): picture 1,002 cases: **0 wrong** (135 unsure, all fully vowelled); held-out 300 (new seeds 9,200,001+): **0 wrong**; real PDFs: 109/109 facts on the right page first; find 10,000 HARD: 98.7 % first, 99.95 % top 3; find held-out 1,000: 99.0 % / 100 %; check 10,000: 0 wrong.

**6. Practice task.** Add a PDF to a test library, then run
`echo '{"op":"picture","book":1,"page":"1","mark":"a sentence from that page"}' | python -I library.py C:/Lib/Test`.
Open the picture it names, and draw the boxes on it with any image tool (x0, y0 → x1, y1). Are your words inside?

**7. New terms.**
| English | Egyptian Arabic | Meaning |
|---|---|---|
| reading order | ترتيب القراءة | the order a person reads the words in |
| visual order | ترتيب العرض | the order things are drawn on the page, left to right |
| bounding box | مستطيل الحرف | the small rectangle each letter takes on the page |
| cache | نسخة محفوظة مؤقتًا | a copy kept to save time, which can always be made again |
| threshold | حد فاصل | the number where code decides yes or no (here 80 %) |

## Lesson 68 — The 📚 Libraries screens, and 📖 chips that open the real page (شاشات المكتبات، و📖 بتفتح الصفحة الحقيقية)

**1. What we built and why.**
*Everyday analogy:* a good engineer who answers "check the ground first" also hands you the manual **open at page 42** with the line under a yellow highlighter. If the engineer quotes a page that doesn't say it, a careful assistant checks before you see it and sends the engineer back to fix it. If it's still wrong, the assistant says so in red, never hiding it.
*The real thing (Ali's OK on LIB-U1–U12):* in the chat, the AI picks the library ("📚 Using Crane manuals · Change"), or Ali picks one with the 📚 button. Every citation becomes a 📖 chip (book · page). **Code** checks every chip (real book, real page, the sentence and numbers on that page). A wrong one goes back to the AI, up to 3 tries. Still wrong → a coral "Not found on its page" line with a link. Tapping a chip opens the page **beside** the answer with the sentence marked in gold; ‹ › go through the answer's pages. The new **📚 Libraries** screen in the sidebar: the list, + New library, an ask box whose answers look like the chat's, + Add books / A folder / drop files with a progress card, "Watch its folder" (off by default; a missing book leaves only after Ali says yes), Remove… asks first and never touches the file. "add these to my crane manuals" with files in the box asks "Add 3 books to 📚 Crane manuals?" first.

**2. The key code** (`src/library.ts`: how the 📖 chips are cut out of the answer):
```ts
export function splitCites(answer: string): Piece[] {
  const out: Piece[] = [];
  let at = 0, n = 0;                                    // at = where the last piece ended; n = which citation
  for (const m of answer.matchAll(CITE)) {              // CITE finds "[Book, p. 42]" and "[كتاب, ص ١٢]"
    if (m.index! > at) out.push({ text: answer.slice(at, m.index) });   // the words before it, untouched
    out.push({ cite: m[0], title: m[1].trim(),          // the chip: its exact text, the book…
      page: westDigits(m[2]).replace(/\s+/g, ""), n: n++ });             // …and the page (١٢ → 12)
    at = m.index! + m[0].length;
  }
  if (at < answer.length) out.push({ text: answer.slice(at) });         // the words after the last chip
  return out;                                           // joined again = the answer, letter for letter
}
```
The screen only **draws**: whether a chip is gold or coral comes from Rust + `library.py`, which checked it (`citeFor` matches each chip to its check by place).

**3. Safety.**
- *Wrong facts:* nothing the AI cites is shown as checked unless code found it on that page. A wrong one is shown in coral, never hidden. If the check itself fails, the line says "could not be checked" instead of looking fine.
- *A bug we found:* the helper's answer had `"ok": false` (the citations were wrong) and the main program then wrote `"ok": true` (the helper ran fine) **over it**, so wrong citations looked right. Fixed by renaming the check's field to `all_right`, with a Rust test that sends a wrong page and must see it reported.
- *A second bug (found by the screenshot run):* files left waiting in the chat box went along with a question asked from 📚 Libraries. Now a Libraries question never takes them (`ask(text, true)`), with a test.
- *Your files:* adding reads a book, never changes it. Remove… takes it out of the library only. "Watch its folder" is off until Ali switches it on, and a book that disappeared from the folder leaves only after Ali says yes.
- *Privacy:* everything stays on the laptop; the line under each answer says "nothing sent".

**4. How it looks.** `docs/img/library_page_light_1280.png` (the answer with its 📖 chips, the coral line, and page 42 beside it, the sentence in gold), `library_screen_dark_390.png` (the Libraries screen on a phone width), `library_addask_*`, `library_everything_*`, `library_picker_*`, `library_ask_*` (light + dark, 1280 + 390).

**5. Practice task.** In `tests/library.test.ts`, add one line to "Ali's examples": `splitCites("See [Grove GMK 5250L, page 12] and [دليل الونش, صفحة ٣]")` gives 2 chips, with pages "12" and "3". Run `npx vitest run tests/library.test.ts`. Then remove `صفحة` from `CITE` in `library.ts`, watch your test fail, and put it back.

**6. New terms.**
| English | Egyptian Arabic |
|---|---|
| citation | استشهاد / مرجع (الكتاب والصفحة) |
| chip | زرار صغير (شارة) |
| side panel | لوحة جنب الإجابة |
| highlight / mark | تعليم بالأصفر |
| regression test | اختبار يمنع الغلطة ترجع تاني |
| field name clash | اسمين لنفس الخانة بيكتبوا فوق بعض |
| progress card | كارت التقدّم |
| watch a folder | مراقبة فولدر |

Numbers (2026-12-07): 📖 chips 10,000 HARD: 0 wrong (69.2 % different shapes), held-out 2,500: 0 wrong; "add these to my …" 10,000 HARD: 0 wrong (88.8 %), held-out 2,500: 0 wrong (it caught "ممكن تضيف" not being understood; fixed); the lines under an answer 10,000: 0 wrong (81.2 %), held-out 2,500: 0 wrong (they caught "1 citations" and spaces inside the quote; fixed). Rust: all desktop tests pass, clippy clean; vitest 269 passed; screenshots 4 × all checks passed.


## Lesson 69 — Finding a library page by meaning, not only by words (البحث في المكتبة بالمعنى، مش بالكلمات بس)

**1. What we built and why.**
*Everyday analogy:* a librarian who only matches words can't help when you ask "can I set up on soft soil?" but the manual says "الأرض يجب أن تكون صلبة". A good librarian knows both mean the same thing. That is meaning search: every paragraph gets a "meaning fingerprint" (بصمة المعنى), a list of 384 numbers. Paragraphs that mean the same thing get close fingerprints, whatever language or words they use.
*The real thing:* the small meaning model (multilingual-e5-small, MIT, already in the app for web search) runs in the engine on the laptop. Rust keeps every passage's fingerprint in `<library>/meaning.bin`, tied to a check number of the passage's text, so a changed or removed passage loses its old fingerprint. Each search:
1. Rust makes missing fingerprints for up to 8 s, saves them, and finds the 200 passages closest in meaning to the question.
2. `library.py` blends the two scores: **meaning + 0.02 × (word score ÷ best word score)**. The 0.02 was chosen by measurement, not by taste.
3. Until every passage has its fingerprint, the search is by words alone, and the AI is told so in `found_by` ("words (meaning still being prepared: 1,200 of 4,212 passages)").

**2. The key code** (`library.py`):
```python
def fuse_scores(word, meaning, way):
    if way == "words" or not meaning:          # no meaning list → the word search, unchanged
        return dict(word)
    top = max(list(word.values()) + [1e-9])    # the best word score, to scale words to 0..1
    ww = BLEND_WORDS.get(way, 0.02)            # how much words count (measured: 0.02 is best)
    floor = min(meaning.values()) - ww - 1e-6  # not in the meaning list = less close than all in it
    return {i: meaning.get(i, floor) + ww * max(word.get(i, 0.0), 0.0) / top
            for i in set(word) | set(meaning)} # meaning leads; shared words break near-ties
```

**3. Safety.**
- *Wrong answers:* every page is still cited, and code still checks each 📖 against the page (Lesson 68). Meaning only changes which pages the AI reads first.
- *Two bugs the measurement found:*
  - In a small library, everyday words ("when", "must", "لازم") looked "rare" and pulled up the wrong page. They are now capped at 0.3 (`COMMON`). The word search stayed as good: 98.7 % first, 99.95 % in the top 3 on 10,000.
  - A passage missing from the meaning list counted as close as the last one listed, so its word points could lift it above the real answer. It now always ranks below every listed passage.
- *Honest limit:* the small model is weak from English questions to Arabic pages. The real-model test prints this case instead of hiding it. A bigger meaning model is an option for Ali.
- *Privacy:* the model runs on the laptop; nothing is sent. It loads only when it fits next to the chat model.
- *Your files:* `meaning.bin` is written to a `.part` file first, then renamed, so a crash never leaves half a file. A damaged file is simply made again.

**4. How it looks.** Nothing new on screen. In the chat, the answer can now come from the Arabic page for an English question. Diagram:
```
question ──► meaning model ──► 200 closest passages ─┐
         └─► word search (library.py) ───────────────┴─► blend ─► pages for the AI ─► 📖 checked
```

**5. Practice task.** In `test_meaning.py` → `Always.test_fuse`, add a case: word = {1: 5.0, 2: 9.0}, meaning = {1: 0.80, 2: 0.70}. Work out by hand which passage wins with "blend" (1: 0.80 + 0.02 × 5/9 = 0.811; 2: 0.70 + 0.02 = 0.72), then assert it. Then try "blend20" and see whether the answer changes.

**6. New terms.**
| English | Egyptian Arabic |
|---|---|
| meaning fingerprint (embedding) | بصمة المعنى (أرقام بتوصف معنى الجملة) |
| cosine similarity | قد إيه بصمتين قريبين من بعض |
| fusion / blend | دمج النتيجتين |
| held-out set | اختبار جديد ماشافهوش الكود قبل كده |
| everyday word (stop word) | كلمة عادية (زي "في"، "لازم") |
| sync | مزامنة (تحديث البصمات) |

Numbers (2026-12-07, real model, 10,000 generated libraries, HARD: 6,455 different shapes; held-out 2,500 new seeds), top 1 / top 3:
| way | 10,000 | held-out 2,500 |
|---|---|---|
| words only (before) | 35.8 / 43.3 % | 34.9 / 41.2 % |
| meaning only | 39.1 / 50.9 % | 40.3 / 51.9 % |
| **blend (built)** | **41.3 / 54.3 %** | **41.9 / 54.9 %** |

These cases are made hard on purpose: near-miss pages, reworded questions, and English questions for Arabic pages. Asking in another language than the page: 11.2 → 20.1 % (held-out). Egyptian questions: 30.6 → 34.4 %. Rust: the library tests pass, clippy clean.

## Lesson 70 — Reading scanned pages (OCR) on the laptop (قراءة الصفحات المتصوّرة بالـOCR على اللابتوب)

**1. What we built and why.**
*Everyday analogy:* a scanned PDF is a photo album of pages. You can look at them, but you can't press Ctrl F, because there are no letters inside, only dots. OCR is a careful typist who looks at each photo and types out what it says. Then the library can search it like any other book.
*The real thing:* `library.py` → `op_ocr`:
1. Take a page that has almost no text (fewer than 3 words).
2. Draw it as a picture with pypdfium2 (scale 3, measured better than 4).
3. RapidOCR (Apache-2.0) finds the lines.
4. The Arabic PP-OCRv5 model (Apache-2.0, also reads English) reads them.
5. `ocr_line` puts each line in reading order. Then the text is saved with `ocr = 1`, its passages are indexed, and the book's "scanned pages" count goes down.

Each page is read once. A book file that changed since it was added is refused. The download and its screens wait for Ali's picks (options page S/D/P).

**2. The key code** (`library.py`):
```python
_OCR_GLUE = re.compile(r"(?<=[0-9٠-٩])(?=[ء-ي])|(?<=[ء-ي])(?=[0-9٠-٩])")

def ocr_line(s):
    s = _OCR_GLUE.sub(" ", s)                 # "لجسم487" → "لجسم 487": never turn a number around
    toks = [t[::-1] if any(_arabic_letter(c) for c in t)  # the model gives Arabic letters left to right:
            else _ocr_number(t)               #   turn each Arabic word around; "85o74" → "85074"
            for t in s.split()]
    return rtl_lines(" ".join(toks))          # words of a mostly-Arabic line read right to left

def _ocr_number(t):                           # only a word with a digit and nothing but o/O , . % :
    if any(c.isdigit() for c in t) and all(c.isdigit() or c in "oO,.%:;" for c in t):
        return t.replace("o", "0").replace("O", "0")
    return t                                  # real words ("to", "on") are never touched
```

**3. Safety.**
- *Wrong numbers:* OCR can miss or misread a number. That is the most dangerous mistake for Ali (a pressure, an interval, a price), so:
  - every search result from a read page carries `"scanned": true`;
  - the AI is told to write "(read from a scanned page; check the page)" after such a number;
  - the 📖 chip opens the real page picture so Ali can check it.
- *Bugs found by measuring:*
  - the letter o read as zero ("85o74");
  - a number glued to an Arabic word would have come out backwards (487 → 784). Both are fixed, each with a test.
  - A second "number reader" was tried for numbers the Arabic model drops, but it read "6" as "2". A wrong number is worse than a missing one, so it was **not** used.
- *Licences:* python-bidi (LGPL), which RapidOCR wants for Arabic, is not shipped; `ocr_line` does that job. tqdm and certifi (MPL-2.0) are left out of the pack. Everything shipped is MIT, BSD or Apache-2.0.
- *Downloads:* nothing is downloaded until Ali says yes (122.6 MB, pinned versions, fingerprints checked).
- *Privacy:* the pages are read on the laptop; nothing is sent.
- *Old libraries* open unchanged (a test builds one from before schemas 2 and 3).

**4. How it looks.**
```
scanned PDF page ──► picture (scale 3) ──► find lines ──► read each line ──► reading order ──► searchable
                                                                              (ocr_line)       + "scanned": true
```
The screens are on the options page: https://claude.ai/artifact/817Ly7jAWp6UB1XjNR8KMm (waiting for Ali's picks).

**5. Practice task.** In `test_ocr.py` → `test_line_order`, add: `L.ocr_line("ةعاس 1o0 لك")` must give `"كل 100 ساعة"`. Work it out by hand first: which part fixes "1o0", and which turns the Arabic words around? Run `python3 -m pytest -q test_ocr.py`.

**6. New terms.**
| English | Egyptian Arabic |
|---|---|
| OCR (optical character recognition) | قراءة الكلام من الصورة |
| scanned page | صفحة متصوّرة (صورة مش نص) |
| text detection | لقي أماكن السطور في الصورة |
| text recognition | قراية الحروف في السطر |
| reading order | ترتيب القراية (يمين لشمال في العربي) |
| dpi (dots per inch) | دقة الصورة (نقط في البوصة) |
| licence (LGPL / MPL) | الرخصة (رخص بتفرض شروط على البرنامج) |

Numbers (2026-12-07). The scans were made here: browser-printed pages (Arabic, English, mixed) turned into pictures at 150–300 dpi, with tilt, blur, noise, low contrast and JPEG, saved as picture-only PDFs.

| set | fact found, right page first | words read right | numbers read right |
|---|---|---|---|
| main, 60 books / 110 pages (71 shapes) | 80.9 % | 83.3 % | 54.8 % |
| first held-out, 30 / 60 (seen, used to find the 487 bug) | 68.3 % | 77.4 % | 43.4 % |
| **new held-out after the fix, 30 / 63** | **82.5 %** | **78.8 %** | **48.2 %** |

Clean 300 dpi pages read best (English 99.6–100 %, Arabic 87 %). 150 dpi with heavy damage is weak (Arabic 61–67 %).

Why not 10,000: each book takes about 1 minute here on a CPU, so 10,000 would take about a week. The big run belongs on the PX13.

The weak spot is numbers inside long Arabic lines: the Arabic model sometimes drops them. Hence the "scanned" warning.

## Lesson 71 — Turning long recordings into text, and measuring speech models honestly (تحويل التسجيلات الطويلة لكلام مكتوب، وقياس موديلات الكلام بأمانة)

**1. What we built and why.**
*Everyday analogy:* a typist who hears a one-hour meeting can't hold it all at once. They stop the tape at each natural breath, type that bit, write the time next to it, and go on. If someone talks for a long time without a breath, they stop anyway at the end of their memory.
*The real thing* (`app/sidecar/transcribe/transcribe.py`):
- `read_wav` reads a WAV file (16-bit whole numbers or 32-bit floating point, mono or stereo, any rate) and makes it 16 kHz mono.
- `cut_from_loudness` measures loudness every 30 ms and cuts at the longest pause before 27.6 s. If nobody paused, it cuts anyway. Each piece gets 0.2 s of margin, so the soft start or end of a word is never cut off. Pieces stay at 28 s or less, because the speech models read about 30 s at a time.
- Each piece goes to the speech model in the app's own engine (llama.cpp `/v1/audio/transcriptions`, on the laptop). The text comes back with its start and end time, ready as plain text, timed text or SRT subtitles.
- `asr_eval.py` measures a model: word errors (WER) and letter errors (CER) on real recordings.

**2. The key code** (`transcribe.py`):
```python
loud = sorted(db)[int(0.9 * (len(db) - 1))]            # how loud this recording's talking is
quiet = [v < loud - 20 or v < -55 for v in db]          # quiet = 20 dB under that (phone or studio alike)
while end - start > FORCED:                              # still more than one piece left
    inside = [... pauses whose middle is before start + FORCED]
    good = [p for p in inside if p[0] >= PAUSE]          # real pauses: 0.35 s or longer
    if good:
        cut = max(good, key=lambda p: (p[0], p[1]))     # the longest pause (if equal, the later one)
        out.append((start, cut[2])); start = cut[3]
    else:
        out.append((start, start + FORCED)); start += FORCED   # no breath for 27.6 s: cut anyway
out = [(a, b) for a, b in out if b > a]                  # even a tiny piece holds speech: never dropped
```
Measuring "quiet" relative to the recording's own loudness means a quiet phone voice note and a loud studio file are cut the same way.

**3. Safety.**
- *Lost words:* three real bugs were found by the 10,000-recording generator and fixed. Tiny pieces were dropped (their speech was lost), so nothing is dropped now. The soft edges of words were cut, so a 0.2 s margin was added. The margin pushed pieces over 28 s, so pieces are now planned at 27.6 s. The test now checks forced cuts at 27.6 s; that is a design change, said openly.
- *Made-up text:* on one unclear clip, Qwen3-ASR wrote a real-looking sentence that nobody said ("أحبك يا صديقي أنا."). Whisper wrote nonsense on the same clip. So every line gets ▶ to listen, and nothing is called "checked" just because the model wrote it.
- *Privacy:* the audio never leaves the laptop. The engine runs on 127.0.0.1.
- *Licences:* Qwen3-ASR is Apache-2.0, Whisper is MIT, Jais-ASR is Apache-2.0, and the test recordings (Google FLEURS) are CC-BY-4.0. All are safe for business use.
- *Jais:* Jais-ASR needs a patched engine from its makers. Building that patched engine in this cloud session was refused by the safety check, and we didn't work around it. It will be built by the build pipeline and measured on the PX13.

**4. How it looks.**
```
recording ─▶ loudness every 30 ms ─▶ cut at pauses (≤ 28 s) ─▶ speech model (on the laptop) ─▶ text + times
  ▁▃▆▇▆▃▁ ▁▁ ▃▆▇▆▅▃ ▁▁▁ ▅▇▆▃            |piece 1|   |piece 2|   |piece 3|        00:00:00,000 --> 00:00:04,210
```
The options page with the measured numbers: https://claude.ai/artifact/1XfD9kwoYy7FHCfnowJ1Y5

Measured here (150 clips each, Google FLEURS test sets, 4-core cloud CPU):

| Model | Egyptian speakers (WER / CER) | English (WER / CER) | Seconds per clip |
|---|---|---|---|
| Qwen3-ASR 1.7B (8-bit) | 10.9 % / 4.6 % | 4.3 % / 2.2 % | 4.1 |
| Whisper large-v3-turbo (int8) | 12.4 % / 4.5 % | 5.0 % / 2.3 % | 9.8 |
| Jais-ASR (4-bit) | to measure on the PX13 | to measure on the PX13 | — |

Honest limits:
- FLEURS speakers are Egyptian but read formal Arabic aloud. Street Egyptian Arabic in real voice notes will be harder for every model, which is why option E4 tests 30 of Ali's own voice notes.
- Speeds are from the cloud CPU; the PX13 will be measured.

Tests: cutting 10,000 recordings, 0 wrong (91.6 % different shapes); held-out 2,500, 0 wrong. Unit tests: a real WAV becomes SRT; a float32 stereo file gives the same result as 16-bit; a non-WAV file is refused.

**5. Practice task for Ali.** In `transcribe.py`, change `PAUSE = 0.35` to `PAUSE = 1.0` and run `python3 -m pytest -q test_transcribe.py`. Do the tests still pass? Think about what happens to a fast talker who only pauses for half a second. Then put it back.

**6. New terms.**
- transcription / تفريغ الكلام (تحويل الصوت لكتابة)
- WER (word error rate) / نسبة الكلمات الغلط
- CER (character error rate) / نسبة الحروف الغلط
- loudness, dB / علو الصوت، ديسيبل
- sample rate (16 kHz) / عدد العينات في الثانية
- WAV, PCM, floating point / ملف صوت خام، أرقام صحيحة، أرقام عشرية
- SRT subtitles / ملف ترجمة بالتوقيت
- hallucination (made-up text) / الموديل بيألّف كلام ما اتقالش
- held-out set / مجموعة اختبار جديدة ما شافهاش الكود قبل كده

## Lesson 72 — Reading a WhatsApp chat export, and finding each voice note's file (قراءة شات واتساب المُصدَّر، ولقي ملف كل فويس)

**1. What we built and why.**
*Everyday analogy:* a WhatsApp export is like a printed logbook. Every entry starts with a stamp (date, time, who), and a long entry carries on over the next lines without a new stamp. If the voice recordings were not packed with the log, you have a box of tapes labelled only with the day and the minute they were saved. You put each tape next to its log entry by time, and you mark the ones you are not sure about.
*The real thing* (`app/sidecar/transcribe/chat_export.py`):
- `parse_whatsapp` reads the export exactly as phones write it:
  - Android or iPhone; English or Arabic phone language; 12 or 24 hours;
  - day or month first; Arabic-Indic digits (٣١/١٢); hidden direction marks;
  - messages over several lines; system notices;
  - attachments: "(file attached)", "(ملف مرفق)", "<attached: …>", "<Media omitted>", "<الوسائط غير مضمنة>".
- `parse_telegram` reads Telegram's `result.json`. Its voice notes are always included, so nothing needs matching.
- `match_voice` puts files from the phone's Voice Notes folder next to the chat's voice-note messages, by day and time.

**2. The key code** (`chat_export.py`):
```python
def _date_order(heads):
    can_dm = all(1 <= b <= 12 and 1 <= a <= 31 for _, a, b, *_ in heads)   # can it be 31/12?
    can_md = all(1 <= a <= 12 and 1 <= b <= 31 for _, a, b, *_ in heads)   # can it be 12/31?
    if can_dm and not can_md: return True, False     # a day above 12 decides: day first, sure
    if can_md and not can_dm: return False, False    # month first, sure
    dm_ok, md_ok = ordered(True), ordered(False)     # which order keeps the chat in time order?
    if dm_ok != md_ok: return dm_ok, False           # only one works: sure
    return True, True                                # both work: day first (Egypt), and SAY it was a guess
```
That last `True` is honesty: the app tells Ali "I wasn't sure if 05/06 is 5 June or 6 May" instead of guessing silently.

**3. Safety.**
- *Wrong matches:* time can't prove which voice note is which. If your note was deleted and another chat's note was saved in the same minute, they look the same. So no time match is ever called "sure":
  - "close" means the only file within 2 minutes (measured right 99.8 % of the time);
  - "unsure" means it's possible;
  - both get ▶ so you can listen and confirm.
  - Exact matches come from exporting **with media**: then the chat names each file.
- *Your words:* the message text is kept exactly as typed (marks, Eastern digits, emoji). Only the code reading the header uses a cleaned copy.
- *Bad files:* junk input never crashes (tested), and an impossible date never starts a message.
- *Privacy:* everything is read on the laptop.

**4. How it looks.**
```
"٣١‏/١٢‏/٢٠٢٦، ٩:٠٥ م - علي: إزيك ١٢"  →  time 2026-12-31 21:05 · sender علي · text "إزيك ١٢"
"[31/12/2026, 9:06:00 PM] Omar: ‎<attached: 00000012-AUDIO-….opus>"  →  voice note, its own file (exact)
"… - Omar: <Media omitted>"  +  Voice Notes/PTT-20261231-WA0012.opus saved 21:06:06  →  close (6 s apart) ▶
```
The screens are on the Transcriber options page (group W).

**5. Practice task.** In `test_chat_export.py` → `test_ali_examples`, add an Android English line with a narrow space before PM, like phones write it: `"12/31/26, 9:05 PM - Ali: test"`. Check that the time is `2026-12-31T21:05:00`. Then remove `" ": " "` from `_SPACES` and watch it fail.

**6. New terms.**
| English | Egyptian Arabic |
|---|---|
| export (a chat) | تصدير الشات |
| header (of a message) | أول السطر (التاريخ والوقت واسم اللي بعت) |
| direction mark (hidden) | علامة اتجاه مخفية |
| match by time | مطابقة بالوقت |
| with media / without media | مع الوسائط / من غير الوسائط |
| ambiguous date | تاريخ ممكن يتقري بطريقتين |

Numbers (2026-12-07):
- Reading chats: 10,000 generated chats (HARD: both phones, both languages, 12/24 h, d/m and m/d, Eastern digits, marks, multi-line, captions, CRLF, BOM; 63.1 % different shapes): **10,000 exactly right** (every time, sender, text, attachment). Held-out 2,500: **2,500 exactly right**. 23 % of chats have only days ≤ 12, so the date order there is an honest, told guess.
- Matching: 10,000 cases (68,696 messages; busy phones with up to 20 other voice notes a day; late downloads; deleted notes): "close" right **99.79 %** (6,237 / 13 wrong); held-out 99.81 %. Everything else is shown as "unsure" or "not found".

## Lesson 73 — The 🎙 Transcriber screen, and choosing the right sound reader by measuring (شاشة التفريغ، واختيار قارئ الصوت الصح بالقياس)

**1. What we built and why.**
*Everyday analogy:* think of a typist with a tape deck. You hand over tapes (● Record, Add files, drop them). They go in a tray and are typed one at a time, in order. Each typed page shows the minute of every line, and you can rewind to that minute (▶). Lines the typist couldn't hear well are marked in coral, so you know which ones to listen to. Before typing, every tape has to be *played*. Some tapes are a kind the office's own player reads badly, so we lend them to a better player: the one already built into Windows.
*The real thing:*
- `src/TranscriberScreen.tsx` shows the list on the left (Done, Reading… 31 of 48 minutes · 64 %, Waiting) and the text on the right.
  - The text has times, ▶ per line, speaker names you rename everywhere, and coral "not sure" lines.
  - Save as Word / PDF / Subtitles (SRT), Add to a library, Copy. Remove… asks first and never touches the original file.
- `src-tauri/src/transcriber_app.rs` is the worker. It takes one recording at a time, loads the speech model through the memory planner, and sends each line to the screen as soon as it is written.
- The speech model (Qwen3-ASR, 2.3 GB, Apache-2.0) is downloaded only after you say yes.
- **The reader choice was decided by measuring.** WhatsApp and Telegram voice notes are "Ogg Opus" files.
  - Our pure-Rust reader (opus-pure) was compared with the official Opus library on 9,609 generated voice notes. It matched on **9,561 (99.50 %)**. On 48 it produced bursts of wrong sound (10–75 % of the note), mostly when the phone's error protection ("FEC") was on.
  - The window's own reader (WebView2 = Chromium, which uses the official library) matched on **9,609 of 9,609 (100 %)**.
  - So Ogg Opus now goes to the window's reader. The Rust reader is only the backup (and tells whether a file was cut short).

**2. The key code** (`transcriber_desk.rs`, `read_sound`):
```rust
if audio::kind(&bytes) == Kind::OggOpus {                 // WhatsApp/Telegram voice note?
    it.cut_short = audio::decode(&bytes)                   // the Rust reader only checks: did it end early?
        .map(|d| d.cut_short).unwrap_or(false);
    return Ok(false);                                      // false = "let the window's reader read it"
}
```
And in the window (`transcriber.ts`):
```ts
const buf = await new OfflineAudioContext(1, 1, 16000).decodeAudioData(bytes); // official decoder, 16 kHz
await invoke("transcriber_put_sound", wav16(mono(chs)), { headers: { "x-id": id } }); // back to Rust
```
If the window can't read it, `reader_failed` runs the Rust reader as a backup, so a half-downloaded note still gives what is there.

**3. Safety.**
- *Wrong text that looks right:* every line keeps the model's own confidence. Low-confidence lines are coral with "not sure" and a ▶, so you check them by ear instead of trusting them.
- *Your files:* Remove deletes only the Transcriber's copy of the text. The original recording is never touched (tested). File names are made safe for Windows: 10,000 hard names tested (`< > : " / \ | ? *`, trailing dots and spaces, Arabic, emoji).
- *Privacy:* the microphone is used only after you press ● Record, and Windows asks the first time. Sound and text stay on the laptop.
- *Downloads:* the 2.3 GB model asks first and shows its licence. Its files are checked by SHA-256 before use.

**4. How it looks.**

![Transcriber, light](img/transcriber_light_1280.png)
Dark and phone: `img/transcriber_dark_1280.png`, `img/transcriber_light_390.png`, `img/transcriber_dark_390.png`. Save + Remove ask: `img/transcriber_save_*.png`. The model ask: `img/transcriber_model_*.png`.

**5. Practice task.** In `tests/transcriber.test.ts` → "Ali's examples", add `expect(clock(3599.9996)).toBe("1:00:00")`. Explain why it is not "59:59". (Hint: the time is rounded to the millisecond first, exactly like the Rust side, so subtitles and screen agree.)

**6. New terms.**
| English | Egyptian Arabic |
|---|---|
| decoder (sound reader) | قارئ/فاكك الصوت |
| reference library | المكتبة المرجعية (الرسمية) |
| error protection (FEC) | حماية من الأخطاء |
| backup path | طريق احتياطي |
| confidence (of a line) | درجة تأكد الموديل |
| subtitles (SRT) | ترجمة/سطور على الفيديو |

Numbers (2026-12-07):
- Opus readers vs the official library: 9,609 generated voice notes (all rates, mono/stereo, 10–60 ms packets, 6–96 kbps, FEC, WhatsApp shape, HARD: loud, DC, silence, cut short; 1,023 shapes). Pure-Rust: 99.50 %. Window (Chromium): **100.00 %**, 0 errors.
- Screen helpers: 10,000 cases each (times vs the Rust oracle, live lines arriving shuffled and twice, WAV writer with NaN/∞/loud, channels → mono): all pass; held-out seed 9182736: all pass.
- Screenshots: 4 sizes × themes with 30+ checks each: all pass.

### Lesson 73b — A recording in the chat (TR-U2, TR-U3) (تسجيل في الشات)
**What and why.**
*Analogy:* you hand your secretary a tape and ask "what do I need to do?".
- A short tape: they type it on the spot, put the typed page on the desk, then answer under it.
- A long one: they say "I'll come back to you". They type it while you carry on working, and answer when it's done.

*The real thing:*
- `chat_send` (lib.rs) passes the attached sound files to `transcriber_app::hear_for_chat`.
- A recording up to 5 minutes is waited for, with progress in the chat. Its exact text (made by code from the saved lines) is shown above the answer.
- The AI gets the text as a note: "don't repeat it; answer what was asked; give times like [0:13]; say when a line is not sure".
- A longer one, or one waiting more than 20 s behind another, ends the turn with "keeps going in the 🎙 Transcriber". The window keeps the question (`sa_hear_later`) and asks it again by itself when the recording is done.

**Key code** (`transcriber_app.rs`):
```rust
if items.iter().any(|i| i.seconds > CHAT_WAIT_S && i.state != "done")   // over 5 minutes, not finished
    || (behind && t0.elapsed() > CHAT_QUEUE_WAIT) {                       // stuck behind another recording
    emit(ChatEvent::HearLater { ids, name, seconds: total, text });      // the screen keeps the question
    return Hear::Later;                                                   // this turn ends; Ali keeps chatting
}
```

**Safety:**
- The AI never retypes the transcript, so it can't change a word or a time. What you see is the saved text.
- A transcript too long for the model is cut with a clear "(the rest … is left out here)". Never silently.
- A question waiting for a recording is asked exactly once (tested 10,000 times), and never if storage is broken.

**Practice:** in `transcriber_app.rs`, change `CHAT_WAIT_S` to 60.0 and say which of your voice notes would then go to the Transcriber list instead of being answered on the spot.

**Terms:** wait in the chat / يستنى في الشات · goes on in the background / يكمل في الخلفية · note to the model / ملاحظة للموديل.

**Numbers:**
- The model's note: 10,000 cases (HARD: Arabic, emoji, marks, line breaks, text that looks like "(not sure)" or "[0:13]", up to 6,000 lines). Every line came out exactly, with its time and flag, and the cap was respected. Held-out seed 31337: all pass.
- Waiting questions: 10,000 + held-out seed 4242: all pass.
- Screenshots: chat short + long, light/dark, 1280 + 390: all checks pass.

![Recording in the chat](img/transcriber_chat_light_1280.png)

### Lesson 73c — A WhatsApp or Telegram chat as one readable record (TR-U8–U10) (شات واتساب كسجل واحد مقروء)

**1. What we built and why.** Think of a chat export like a box of letters where some envelopes hold a cassette tape. The app opens the box, reads every letter in order, finds which tape belongs to which envelope, plays each tape and writes its words under its envelope. Then you can read the whole conversation like a book.
In real terms: you press **💬 Process a chat…** (or drop the export's .zip) → `chat_export.py` reads the messages and finds each voice note's file. If the export has the files ("Include media"), every match is **exact**. If not, you choose the phone's Voice Notes folder and the app matches by time. A close match says "Matched by time · 6 s apart". One it isn't sure of says "Not sure · check by playing" and gives you ▶ + Right / Wrong. **Transcribe N voice notes** sends them to the same Transcriber worker; each text appears in its bubble when it is done. Save as Word / PDF / Text.

**2. The key code** (`src-tauri/src/chat_exports.rs`):
```rust
pub fn usable(&self) -> bool {                 // a voice note's file may be used…
    self.path.is_some() && self.how != "none"  // …only if one was found
        && self.check != "wrong"               // …and Ali didn't say "Wrong"
}
pub fn keep_checks(old: &[Voice], new: Vec<Voice>) -> Vec<Voice> {
    // matched again (another folder): Ali's Right/Wrong and the text stay
    // ONLY for a voice note whose file is the same file
    if o.path == v.path && v.path.is_some() { v.check = o.check.clone(); v.item = o.item.clone(); }
}
// the record's words are made by code: the chat's own text + the Transcriber's own lines
let vt = voice_text(v, items.get(&v.item));
```

**3. Safety.**
- **Your files:** the export and the Voice Notes folder are only read. A zip is unpacked into the app's own folder; names that try to climb out (`../`) are skipped, and the size is capped (8 GB / 50,000 files). **Remove…** asks first and deletes only the app's copy. A test checks your files are still there afterwards.
- **No wrong text under the wrong message:** a time match is never called "exact". Android's `<Media omitted>` could be a photo, so a match for it is at best "not sure". (My own first test expected "close" there; the helper was right, and I corrected the test openly.)
- **▶ before Right/Wrong** reads only a path the record holds, and only up to 64 MB.
- **Privacy:** nothing leaves the laptop.

**4. How it looks.**
![A WhatsApp chat as one record](img/transcriber_whatsapp_light_1280.png)

**5. Practice task.** In `chatExport.ts`, `countParts` builds the "✓ 6 messages · 3 people · …" line. Add a part "{n} checked by you" (count the voices whose `check` is "right"), and add a line to `tests/chatExport.test.ts` that checks it.

**6. New terms.**
- export / تصدير الشات (the file WhatsApp makes from a chat)
- unzip / فك الضغط
- path traversal / محاولة الخروج من الفولدر (a name like `../../Windows` inside a zip)
- match by time / مطابقة بالوقت
- record / سجل

**Measured:** opening exports (Python): 10,000 + held-out 2,500: 0 wrong (87 % / 96 % different shapes). The record (Rust): 10,000 + held-out 2,500: every message once, in order, each voice note exactly its own text and tag; 148 / 129 shapes. Screen helpers: 10,000 + held-out: all pass. Screenshots light/dark, 1280 + 390: all checks pass.


### Lesson 73d — Speaker names: who said which line (TR-U6) (أسماء المتكلمين: مين قال أنهي سطر)

#### Part 1 (by the helper AI): telling voices apart, and giving each line its speaker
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
   *label*, never a change to the text; Ali can rename speakers. Licences: MIT + Apache-2.0 + Apache-2.0 (credit in About). (Corrected 2026-12-08: the voice fingerprint model was first written down as CC-BY-4.0; its model page says Apache-2.0.)
4. **How it looks:** `Speaker 1  0:00  يا باشمهندس الونش الـ 100 طن وصل…` / `Speaker 2  0:13  تمام، استخدم الألواح…`
   (see R2 on `mockups/transcriber_options.html`).
5. **Practice task for Ali:** two turns: Hany 0–5 s, Ali 5–9 s. Which name does a line from 4 s to 8 s get, and why?
   (Answer: Ali: 3 s with Ali vs 1 s with Hany.) Then: what does a line from 9 s to 12 s get? (Nobody, `""`: it only touches.)
6. **Terms:** speaker diarization / "مين اتكلم امتى"; embedding / بصمة الصوت (أرقام); clustering / تجميع؛ overlap / تداخل
   في الوقت؛ tie / تعادل؛ held-out set / اختبار بأرقام جديدة محدش شافها.

#### Part 2: the one-time download and naming each recording
**1. Analogy.** Like buying a new tool for your workshop: the shop tells you its price and size first, you say yes, and before you use it you check it's the right part (the SHA-256 is its serial number). Until every part is checked, the tool isn't "installed".
**Real explanation:** `speaker_pack.rs` reads the five files from `speakers.json` (pinned commits, sizes, SHA-256), downloads each one with the same safe downloader as the models (resume, size check, checksum), then `speakers.py install` unpacks the two Python wheels into the app's own folder. A wheel is a zip file, so nothing is installed into Windows. `installed.json` is written last. After each recording is written out, the worker runs `speakers.py name`. Code then checks that the lines came back with the same text and times, and that only names were added.

**2. Key code** (`speaker_pack.rs`):
```rust
let got: Vec<Line> = serde_json::from_value(r["lines"].clone())?;   // the lines, with names
if got.len() != lines.len()                                          // same number of lines…
    || got.iter().zip(lines).any(|(a, b)| a.text != b.text           // …same words…
        || a.start != b.start || a.end != b.end) {                   // …same times
    return Err("names_changed_text".into());                         // else: keep the text without names
}
```

**3. Safety.** Asks first, with every part, its size and its licence (rows add up to the 54 MB shown; a test checks it). A wrong file is deleted and nothing counts as installed. Pause keeps what came. Remove deletes only the pack's folder. If naming fails, the text is kept as written and a line says why.

**4. How it looks.** ![The speaker ask](img/transcriber_speakers_light_1280.png)

**5. Practice task.** In `tests/speaker_pack.rs`, add a check that `from_catalog` gives the segmentation model the name `segmentation.onnx` and that its URL contains its pinned commit `9403a690`.

**6. Terms.** wheel / ملف بايثون جاهز (zip); checksum / بصمة الملف؛ marker file / ملف علامة؛ diarization / مين اتكلم امتى.

**Measured:** naming rule 10,000 + held-out 2,500: 100 % (helper). Real mixes: 98 % speaker count right, 97.7 % lines named right, 0 % people mixed up (helper, 100 + 100). End to end in the app's way here: 10 of 10 two-person recordings named right; 15–32 s of sound took 1.9–4.8 s on this cloud box (the PX13 is still to be measured).

### Lesson 73e — Summary, To do, Translate and Decisions tabs: the AI writes, code checks every time (TR-U5, TR-U10) (تبويبات الملخص والمطلوب والترجمة والقرارات: الذكاء يكتب والكود يراجع كل وقت)

**1. What we built and why.** Think of a site engineer who writes the minutes of a meeting, and a clerk who checks each line against the tape: "you wrote that Hany said this at 0:13 — let me play 0:13." The AI is the engineer (it understands and writes). Code is the clerk (it checks that every `[time]` is a real line of the text). A wrong time goes back to the AI once with the exact problem; what is still wrong is shown with ⚠, never hidden.
Above every finished recording there are now tabs: **Text | Summary | To do | Translate**; above a chat: **Chat with text | Summary | To do | Decisions**. A tab is written the first time it is opened, kept, and written again only if the text changed or Ali presses **Write again**. Each point has its time as a ▶ chip (a recording: press it to hear that line) or as the chat's own date and time. Long recordings are cut into parts of 24,000 letters, each part summarised, then joined once more.

**2. The key code** (`app/desktop/src/tabsText.ts`):
```ts
export function points(text: string): Point[] {
  return (text ?? "").split("\n").map((l) => l.trim())
    .filter((l) => l && l !== "- none")              // empty lines and "none" are not points
    .map((l) => {
      const warn = l.includes("⚠");                  // code could not confirm it
      const times = cites(l);                          // [0:13], [2026-12-07 10:03]
      const words = l.replace(/^- /, "")
        .replace(/\s*⚠.*$/, "")                       // the flag shows as a chip, not as words
        .replace(/\s*\[[0-9: -]+\]/g, "").trim();     // times become ▶ chips
      return { words, times, warn };
    });
}
export function secondsOf(at: string): number {      // "0:13" → 13; a chat date → NaN (no ▶)
  if (!/^\d+(:\d{1,2}){1,2}$/.test(at)) return NaN;
  return at.split(":").reduce((a, x) => a * 60 + Number(x), 0);
}
```
The checking itself is in Rust (`src-tauri/src/tabs.rs`: `check_list`, `check_translation`, `mark`), so the screen can never show a point as checked that code did not check.

**3. Safety.** Everything is written by the model on the laptop; nothing is sent. A made-up time (e.g. `[99:59:59]`) can't look real: it is marked ⚠ "time not found in the text". A translation that drops or swaps a line is caught line by line (every source line must be there once, in order, with its time); a missing line is put back in the original language with "⚠ not translated". If the model is busy or not ready, the tab says so plainly instead of showing an empty list. A kept tab remembers a fingerprint (hash) of the text, so a renamed speaker or new lines make it write again instead of showing old points.

**4. How it looks.** `docs/img/transcriber_tabs_{light,dark}_{1280,390}.png` (Summary with ▶ times), `transcriber_translate_*` (line by line in English), `transcriber_decisions_*` (a chat's decision with its date and time).

**5. Practice task.** In `tests/tabsText.test.ts`, add an example: `points("- call the crane owner — Ali [1:02:05] ⚠ time not found in the text")`. What should `words`, `times` and `warn` be? Then check `secondsOf("1:02:05")` by hand (1 hour + 2 minutes + 5 seconds).

**6. New terms.**
| English | Egyptian Arabic |
|---|---|
| tab | تبويب (تاب) |
| summary | ملخص |
| to-do list | قايمة المطلوب |
| decision | قرار |
| cite (a time) | يستشهد بوقت / يذكر الوقت |
| hash (fingerprint of a text) | بصمة النص |
| regular expression (regex) | نمط بحث في النص |

**Numbers.** Rust engine (stand-in AI with real faults): 10,000 cases — 7,292 bad answers planted, 3,970 fixed when told, 2,974 marked ⚠, 0 shown as checked when wrong, 385 shapes; held-out seed 8675309: 2,500 pass. Screen: 10,000 HARD cases + held-out seed 8675309 pass; 2,500 on every run. Screenshot checks pass (light/dark, 1280/390).


## Lesson 74 — PDF notes that stay beside their sentence (written by the helper AI, merged 2026-12-08) (ملاحظات PDF جنب جملتها)

From `docs/HELPER_NOTES.md` (PDF app step 1). Code: `app/sidecar/pdf/pdf_notes.py`, `notes_layout.js`.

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

### Lesson 73f — Code checks the numbers in a tab too (الكود بيراجع الأرقام كمان)

**1. What and why.** The clerk from Lesson 73e checked only that "0:13" is a real moment. But a summary that says "the **220** t crane" while the line at 0:13 says "**100** طن" has a real time and a wrong number, and numbers are exactly what Ali acts on (tonnes, pounds, sizes, hours). Rule AI1: money and measurements are checked by code. So now every number in a point must appear in the line(s) it cites, and a translated line must keep every number its original wrote with digits.
**2. Key code** (`src-tauri/src/tabs.rs`):
```rust
pub fn why(point: &str, src: &[Src]) -> Option<&'static str> {
    let c = cited(point);                                   // the [times] the point names
    if c.is_empty() || c.iter().any(|t| !src.iter().any(|s| s.at == *t)) { return Some("time"); }
    // every number in the point must be in those lines (digits, Arabic digits ٣٤, or words like عشر / ten)
    (!numbers_not_in(point, &cited_lines(&c, src)).is_empty()).then_some("number")
}
```
`numbers()` reads "6,820" as 6820, "1.2" as 1.2, "٣٤" as 34 and "7:00" as 7; the cited [time] itself is not counted as a number.
**3. Safety.** A wrong number goes back to the AI once ("the number 220 is not in the line it cites"); if it is still wrong, the point stays, marked "⚠ a number not in that line". A translated line with a changed number is kept, marked, with the original's words under it. Honest limit: a number the original wrote only as a word ("عشر دقايق") may become "10" but is not required, because Egyptian words like مية (water / 100), تمن (price / 8), نص (text / half) can't be trusted as numbers. A sum the AI works out itself ("1,500 + 500 = 2,000 pounds") is flagged too, since the line doesn't say 2,000.
**4. How it looks.** `docs/img/transcriber_todo_flag_{light,dark}_{1280,390}.png`: the third To do point is coral with "a number not in that line".
**5. Practice task.** What does `tabs::numbers("KWD 6,820 at 7:30")` give? (Answer: 6820, 7, 30.) Then: why is `[0:13]` in a point not counted as the number 13?
**6. Terms.** number check / مراجعة الأرقام · digit / رقم · Arabic-Indic digits ٠١٢ / الأرقام الهندية · thousands separator / فاصل الآلاف · false alarm / إنذار كاذب.
**Numbers.** Stand-in AI, now with a "wrong number" fault: 10,000 cases (7,728 bad planted → 4,294 fixed when told, 3,112 marked, 0 shown as checked, 436 shapes) + held-out seed 8675309 2,500 (258 shapes). Screen: 10,000 + held-out pass. Two old examples changed openly (one translation dropped "100 t" and "1.2 × 1.2 m"; one expectation counted a number word as required).


## Lesson 75 — The 📄 PDF screen: one screen, many tools, and the screen never touches a file (written by the helper AI, merged 2026-12-08) (شاشة الـPDF: شاشة واحدة وأدوات كتير، والشاشة عمرها ما تلمس ملف)

From `docs/HELPER_NOTES.md` (PDF app steps 2 and 3). Code: `app/desktop/src/PdfScreen.tsx`, `src-tauri/src/pdf_app.rs`, `app/sidecar/pdf/`.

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

*Main session addition (2026-12-08):* a made file now gets an id only if its **real** place (after `..` and links are resolved) is inside Documents\Super App\PDF; before, `PDF\..\other.pdf` would have passed the name check. Test: `ids_stay_the_same_and_only_made_files_get_one`.

**Measured on a real model (2026-12-08, added to Lesson 73f).** `tests/tabs.rs` → `tabs_real_model` sends realistic site talk (Egyptian Arabic, English, both; recordings and chats) to a running engine exactly as the app does. The model here is a small stand-in (Qwen3-4B-Instruct Q4_K_M, Apache-2.0, 4 CPU threads in the cloud box): the PX13's own models are too big for this box, so these are not PX13 numbers. Run it on the PX13 with `TAB_PORT=<engine port> TAB_MODEL=<model> cargo test --test tabs tabs_real_model -- --nocapture`.

| Step (same 12 cases, seed 31, unless said) | To do right in the end | Points left ⚠ (all tabs) | Tabs in the text's language |
|---|---|---|---|
| Times only checked (before today) | 100 % shown as right, but 8 points had a wrong number or line | 0 (8 wrong ones hidden) | 69 % |
| + numbers checked | 67 % | 8 of 210 (all 8 real mistakes, checked by hand: 0 false alarms) | 69 % |
| + "it is said at [time]" in the fix message | 92 % | 2 of 211 | — |
| + language check | 92 % | 2 of 205 | 79 % |
| Held-out seed 77 (found: short chat times) | 92 % | 10 of 223 | 86 % |
| **New seed 2027, after writing short chat times out** | **100 %** | **0 of 175** | **93 %** (To do 83 %) |

The fix round only works if the message says exactly what is wrong **and where the right answer is**: "the number 10 is not in the line it cites; it is said at [0:45]" took To do from 67 % to 92 %. Still open: a small model sometimes writes an Arabic chat's To do in English even when told; the PX13's bigger models are to be measured the same way.

## Lesson 76 — The scanned-page reader as a download you say yes to (قارئ الصفحات الممسوحة كإضافة بتنزّلها لما تقول آه)

**1. What we built and why.**
*Everyday analogy:* buying a spare part for a crane. You don't want a parcel to show up uninvited. You want the supplier to tell you first what is inside, how much it weighs and whether it's genuine. When it arrives, you check every part's serial number against the paper before you fit it. If one number is wrong, the whole parcel goes back and nothing gets bolted on.
*The real thing:* a scanned PDF is only pictures, so the library can't search it (Lesson 70 built the reader). Now the reader is an **add-on / إضافة**, 122.6 MB, downloaded only after Ali says yes:
- `app/engine/catalog/ocr.json` lists 16 files. Each one has an exact version, size and SHA-256 fingerprint (بصمة الملف), written by `scripts/make_ocr_catalog.py` from PyPI's and Hugging Face's own lists.
- `ocr_pack.rs` downloads each file through the same checked downloader as the models. It unpacks the Python parts ("wheels", which are zip files) **in Rust**, into `packs/ocr/lib/`. Only then does it write `installed.json`.
- `ocr_app.rs` holds the buttons: Download, Pause, Remove…, Read them, Pause/Resume. Each book is read by `library.py op_ocr`, and every page is saved as soon as it is read.
- Screens (OCR-U1–U8, as on the combined page):
  - the gold line on a library;
  - the line under a chat answer;
  - the card after adding books;
  - Settings · Add-ons;
  - one ask sheet with every part, its size and licence;
  - a progress bar on the book, plus a line in the bottom bar;
  - a done note that lists the pages with almost no text.

**2. The key code** (`ocr_pack.rs`, `unzip_into`):
```rust
for i in 0..z.len() {
    let mut e = z.by_index(i)?;                       // one file inside the wheel (zip)
    if e.is_dir() { continue; }                       // folders are made as needed
    let name = e.name()?.to_string();
    if !safe_rel(&name) { return Err("unpack".into()); } // "../", "C:\", "/abs", "a/." → refused, whole wheel
    let dest = out.join(name.replace('\\', "/"));     // can only land inside `out`
    std::fs::create_dir_all(dest.parent().unwrap())?;
    let mut w = std::fs::File::create(&dest)?;
    let got = std::io::copy(&mut e.by_ref().take(*budget + 1), &mut w)?; // count real bytes:
    if got > *budget { return Err("unpack".into()); } //   a zip can lie about its sizes
    *budget -= got;
}
```
Everything is unpacked into `lib.new/` first and renamed to `lib/` only at the end, so a half-finished unpack is never used.

**3. Safety.**
- *Nothing by itself:* nothing is downloaded before the gold button, and nothing is read before "Read them". A new scanned book only gets the gold line.
- *Fingerprints:* every file is checked by SHA-256 when it arrives, and each wheel is checked again right before it is unpacked. A wrong file is deleted, the state becomes "failed", nothing is installed, and the screen says so.
- *Zip tricks:* a file inside a zip can be named `../../Windows/x.dll`. A generator tried 10,000 such names plus a held-out 2,500: **0 escaped**, and every unsafe name was refused. The generator also found a real bug: a name ending in `/.` gave a confusing disk error. It is now refused cleanly, and a test guards it.
- *Licences:* every part is MIT, BSD or Apache-2.0. Left out on purpose:
  - python-bidi (LGPL): `ocr_line` does its job;
  - requests + certifi (MPL-2.0) and tqdm: RapidOCR only uses them to download models, so empty stand-ins take their place, and any download attempt fails instead of reaching the internet.
- *Remove…* asks first and deletes only `packs/ocr/`. Pages already read stay searchable (a test checks that Ali's other files stay).
- *Wrong numbers:* a number from a scanned page is still flagged "(read from a scanned page; check the page)" (Lesson 70).
- *Measured honestly:*
  - 60 scanned books (119 pages): the planted fact found on the right page first 79.8 %, words 83.4 %, numbers 53.8 %;
  - held-out 30 books: 84.5 / 83.7 / 59.6 %.
  - RapidOCR 3.10.1 (released 2026-12-08) measured slightly better (83.2 / 86.2 % found), but the gap is about one page and the release is one day old. So the pack keeps 3.9.2 (July 2026); measure again later.
- *Size on disk:* about 290 MB (the page guessed 380 MB). The wheels are deleted after unpacking, and Settings shows the real measured number.

**4. Practice task for Ali.** Open `app/engine/catalog/ocr.json`, find `numpy`, and copy its `url` into a browser. When the file arrives, open PowerShell and run `Get-FileHash <file> -Algorithm SHA256`. Is the hash the same as the catalog's `sha256`? Then change one letter of the catalog's hash in your head: what would the app do? (Answer: delete the file, say "The download didn't pass its check", and install nothing.)

## Lesson 77 — Handwriting turned into typed text (الكتابة بخط إيدك بتتحوّل لكلام مكتوب)

**1. What we built and why.** *Analogy:* you scribble a note in a manual's margin, and a colleague who reads your handwriting well writes it neatly on a sticky note beside the same line. Your scribble stays, and the sticky note can be read by anyone.
*Real:* when Ali writes with **Draw** in the PDF app, strokes made within 2.5 s and close together become **one** writing. A moment after he stops, the app draws that writing black on white as a picture and asks the **vision model already on the laptop** (the "Photos" job) what it says. The answer becomes a **"Handwritten"** card beside the nearest sentence, labelled "Read from your handwriting by the AI: check it". **See my handwriting** shows the ink in the card. Ali can tap the text to correct it, and his correction is kept. If the model says it is a drawing (an arrow or a circle), nothing is added.

**2. The key code** (`app/desktop/src-tauri/src/ink_read.rs`, `clean`):
```rust
if let Some(i) = s.rfind("</think>") { s = s[i + 8..].trim().to_string(); } // drop the model's thinking
for fence in ["```text", "```plaintext", "```"] { s = s.replace(fence, ""); } // drop code fences
if up.contains("NOT_WRITING") { return Err("not_writing"); }            // a drawing stays a drawing
if up.contains("CANT_READ")   { return Err("cant_read"); }              // never guess
// "The text says: …" → just the words; spaces tidied; quotes taken off
if s.chars().count() > MAX_CHARS || lines.len() > 6 { return Err("cant_read"); } // an essay is not a margin note
Ok(s)
```
The model decides the fuzzy part (what the letters are). **Code** checks the shape of the answer before Ali sees it.

**3. Safety.**
- *Privacy:* the picture goes only to the engine on `127.0.0.1` (this laptop). Nothing is sent out.
- *Invented text:* the card always says it was read by the AI and must be checked. The ink is never deleted, and "can't read" shows nothing instead of a guess.
- *One copy:* erasing the ink also removes its typed card, so you never get a card for writing that is gone.
- *Bug found and fixed on the way:* the "Restored…" line above the page disappeared at the first change, so the page jumped up under the pen and the 2nd stroke landed in the wrong place. Now that line stays until you press ✕, and the screenshot script checks that the page never moves between strokes.
- *Measured:* 10,000 / 10,000 generated writings grouped, drawn and placed beside the right sentence (held-out seed too); 10,000 / 10,000 model-style answers cleaned to the exact note. **Not yet measured:** how well the real vision model reads Ali's real handwriting. That needs the PX13 with the model loaded.

**4. How it looks.** `docs/img/pdf_ink_light_1280.png`, `pdf_ink_dark_1280.png`, `pdf_ink_*_390.png` (phone: the card sits under its sentence).

**5. Practice task.** In `ink.ts`, `JOIN_MS = 2500`. If you write slowly, would 4000 be better? What goes wrong if it is too big? (Answer: two separate notes written quickly one after the other would join into one card.)

**6. New terms.**
- vision model / موديل بيشوف الصور
- stroke / خط القلم الواحد
- debounce (wait for a pause) / استنّى لحد ما يقف
- data URL / صورة متحطّة جوّه النص نفسه

## Lesson 78 — Pairing the phone safely (ربط الموبايل باللابتوب بأمان)

**1. What we built and why.** *Analogy:* a new worker comes to the gate of your yard. He shows the pass you gave him (the QR) or says today's password (the 6-digit code). Then you and he each read 4 pictures off your own cards. If they match, you open the gate (Allow). From then on the guard knows his face (his key), and nobody else gets in.
*Real:* Settings → **Phone link** has one button, **Turn on phone link**. **Pair a phone** shows a QR and a 6-digit code that changes every 60 s (the code before still works for 20 s, for someone mid-typing). The phone proves it was invited, both screens show **4 emojis**, and **nothing is paired until Ali presses Allow**. After that only paired phones get answers. **Remove…** asks first, then forgets a phone. The link itself is **iroh** (MIT/Apache): each device is known by its public key, the line is encrypted end to end, it goes straight over the Wi-Fi at home and through a relay when away. The relay only passes along sealed packets it can't read.

**2. The key code** (`app/phonelink/src/pairing.rs`):
```rust
// step 1: the phone sends a SEAL of its random number (its SHA-256), not the number
let hello = Hello { phone_id, name, proof, seal: seal(&phone_nonce) };
// step 2: right code or QR? (5 wrong in all close the invite; it lasts 10 minutes)
let laptop_nonce = check_hello(&mut invite, &hello, now)?;
// step 3: the phone opens its seal; it must match what it sent BEFORE seeing the laptop's number
let emojis = open_seal(&invite, &hello, &phone_nonce)?;
// step 4: 4 emojis from both keys + both numbers: 64^4 = 16.7 million possibilities
// the laptop shows "Ali's Honor wants to connect 🐪 ⚓ 🌙 🔑  [Allow] [Refuse]"
```
The seal stops a stranger in the middle from trying millions of keys until the emojis happen to match: his number is fixed before he sees the laptop's.

**3. Safety.**
- *Strangers:* the phone's identity is the key it proves in the encrypted handshake, never a name it claims. An unpaired key gets "not paired" and nothing else (tested with a real stranger endpoint).
- *Guessing the code:* 5 wrong tries close the invite, even across code changes. The QR's secret is 32 random bytes and can't be guessed. Compares are constant-time.
- *Mistakes:* Refuse pairs nothing. If a second phone asks, the first question is refused. Allow only answers the phone shown on screen.
- *Files:* the laptop's key, the on switch and the paired list are kept in the app's own data folder (`phone/`), never in the repository. Writes go to a side file first, so a crash can't leave half a list. A damaged list pairs **nobody**.
- *Measured:* 10,000 generated pairings, 0 wrong; a held-out seed, 0 wrong; about 51 % different shapes (under the 60 % aim). Real link on one machine: pairing by code in Arabic digits and by QR, Allow, Deny, a stranger refused, the 5-try limit, Remove, and answers in pieces. **Not tested yet:** the relay (away from home). This sandbox blocks the relay hosts, so it gets tested on the PX13 and the phone.

**4. How it looks.** `docs/img/phone_{off,ready,pair,ask,paired,remove}_{light,dark}_{1280,390}.png`.
```
📱 Phone ──QR or code──▶ 💻 laptop
          ◀──its number──
          ──opens seal──▶  both show 🐪 ⚓ 🌙 🔑 → Ali presses Allow → paired
```

**5. Practice task.** In `pairing.rs`, `MAX_TRIES = 5`. With a 6-digit code (1,000,000 possibilities), what is the chance a stranger guesses it in 5 tries? (Answer: 5 in 1,000,000 = 0.0005 %. And Ali would still have to press Allow.)

**6. New terms.**
- pairing / ربط جهازين ببعض
- public key / المفتاح العام (زي رقم البطاقة اللي الكل يقدر يشوفه)
- end-to-end encryption / تشفير من الطرف للطرف
- relay / محطة وسيطة بتوصّل الرسالة من غير ما تقراها
- commitment (seal) / ختم بتثبّت بيه رقمك قبل ما تشوف رقم التاني
- constant-time compare / مقارنة بتاخد نفس الوقت دايمًا عشان محدش يخمّن من السرعة

## Lesson 79 — Notes that the chat can cite like a book page (ملاحظاتك بتتحفظ في المكتبة وتتذكر بالصفحة)
*(Built by the helper AI, Task 11; merged and re-tested 2026-12-08.)*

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

## Lesson 80 — Open the book at the page you need, read the rest while the reader reads (الملف الكبير بيفتح على طول)
*(Built by the helper AI, Task 12; merged and re-tested 2026-12-08.)*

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

## Lesson 81 — One chat on the laptop and the phone, like Claude (محادثة واحدة على اللابتوب والموبايل)

**1. What we built and why.** Imagine one notebook on the office table, and two people writing in it: you at the
laptop and you on the phone. Two rules stop any page from being lost: **before you write, read the newest page**
(someone may have written since you last looked), and **only one pen writes at a time**.
The app now does exactly that. Your chats are saved on the laptop, one file each. The phone's questions are
answered **on the laptop** by a second chat desk (مكتب الشات), made from the same recipe (وصفة) as the window's, so it
uses the same chats, memory (الذاكرة), libraries (المكتبات) and settings. Start a chat on one, continue it on the other.
When the phone adds a turn, the laptop's chat list and the open chat update by themselves.

**2. The key code** (`app/desktop/src-tauri/src/chat.rs`):
```rust
pub fn keep(&self, turn: SavedTurn) {
    static SAVE: Mutex<()> = Mutex::new(());       // one pen: one save at a time in the whole app
    let _one = SAVE.lock().unwrap_or_else(|e| e.into_inner());
    let Some(store) = &self.store else { return };
    let mut cur = self.current.lock().unwrap();
    if let Some(c) = cur.as_mut() {
        if let Ok(d) = store.load(&c.id) {           // read the newest page first
            if d.turns.len() > c.turns.len() { c.turns = d.turns; }   // the other side wrote: keep it
        }
    }
    // … then this turn goes after them and the file is saved
}
```
- `static SAVE` — a lock (قفل) shared by every desk: the phone's desk and the window's desk never write at once.
- `store.load(...)` — reads the file again, so turns written by the other side are not lost.
- Before each answer, `refresh()` also re-reads the chat, so the model sees **every** turn, from both sides.
- The memory file got the same lock (`memory_store.rs` `write_lock()`): two facts saved at the same moment are both kept.

**3. Safety.**
- *Lost turns:* without the "read first" rule, the laptop would save its old copy over the phone's turn. The
  generator checks this on 10,000 random back-and-forths.
- *Answered twice:* a phone with a bad signal may send the same question again. Every question has an id;
  the laptop keeps the ids it answered (`phone/asked.json`, kept across restarts) and sends back the kept answer
  instead of running the model again.
- *Privacy:* only phones you allowed (Lesson 78) can ask; everything stays on your laptop and phone.
- *A test that caught a real bug:* with the lock switched off for a moment, the memory test lost facts 3 runs out
  of 3. With it on: 600 of 600 kept.

**4. How it looks.**
```
 Phone ──"and in Cairo?" (id q7)──▶ Laptop: phone desk ─┐
                                                        ├─ same chats folder · same memory · same libraries
 Laptop window ◀──"chats_changed"── (list + open chat) ─┘
 Same id q7 again (lost signal) ──▶ kept answer, the model is not run twice
```
The phone's screens are built next (Ali's U5, U6, U7); a screenshot comes with them.

**5. Practice.** In `tests/shared_chat.rs`, find `laptop_and_phone_back_and_forth`. Change `r.u(5)` to `r.u(3)` so
resends (`'R'`) never happen, run `PC_N=2000 cargo test --test shared_chat back_and_forth -- --nocapture`, and
compare the number of shapes with the normal run. Why does it go down?

**6. New terms.**
| English | Egyptian Arabic |
|---|---|
| lock (one writer at a time) | قفل (واحد بس يكتب في نفس الوقت) |
| refresh (read the newest copy) | تحديث (اقرا آخر نسخة) |
| race (two writers at once) | سباق (اتنين بيكتبوا في نفس اللحظة) |
| idempotent id (never twice) | رقم الطلب (عشان ما يتعملش مرتين) |
| recipe / builder | وصفة (بتعمل نفس الحاجة كل مرة) |
| event | إشارة/حدث |

**Honest numbers.** Two desks on one chat: 10,000 runs 0 wrong (seed 77) + held-out 10,000 0 wrong (seed 9191),
~70 % different shapes. Laptop + phone requests: 10,000 runs 0 wrong (seed 5) + held-out 0 wrong (seed 31337),
60 % shapes. Two generator mistakes were fixed openly (not the app): the generator's laptop never opened a chat
the phone had started (in real use, Ali taps it first).

## Lesson 82 — Building for a phone from a laptop (cross-compiling) (ازاي بنبني تطبيق الموبايل من اللابتوب)
*(Built by the helper AI, Task 13; 2026-12-08.)*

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

## Lesson 83 — Point at the word, not the whole line (نلوّن الكلمة مش السطر كله)
*(Built by the helper AI, Task 14; 2026-12-08.)*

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

## Lesson 84 — A cache that never helps only eats memory (ذاكرة مؤقتة مابتفيدش بتاكل الرامات وبس)
*(Built by the helper AI, Task 15; 2026-12-08.)*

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

## Lesson 85 — Mark the doubtful word, and agree on what a "word" is (نعلّم الكلمة المشكوك فيها، ونتفق يعني إيه "كلمة")
*(Built 2026-12-08 from Ali's pick N-E, U1–U8.)*

1. **Analogy:** a site engineer checks a drawing and circles the one number he isn't sure of, instead of shading the
   whole sheet. But if he tells the draughtsman "the 8th number" and they count differently (one counts "1.2 × 1.2"
   as one number, the other as three), the wrong number gets fixed. **Real:** the speech model gives a chance for
   every piece of every word. The helper (`transcribe.py`) lays the pieces over the text letter by letter and lists
   the words that had a piece under 42 % (`doubt: [7]`). Rust keeps the list, the screen colours those words. All
   three cut the text into words with **one written-out list of spaces** (Unicode's White_Space): Python's own
   `split()` also cuts at 4 control marks and JavaScript's `\s` at U+FEFF, so "word 7" could have meant two
   different words.
2. **Key code** (`app/desktop/src/transcriber.ts`):
   ```ts
   const SPACES = "\t\n\v\f\r \u0085   -     　"; // same list as Python + Rust
   const SPLIT = new RegExp(`([${SPACES}]+)`);         // the ( ) keeps the spaces in the result
   export function splitLine(text: string, doubt?: number[]): Part[] {
     const set = new Set(doubt ?? []);
     const out: Part[] = [];
     let w = 0;                                         // word number, counted the same way as the helper
     text.split(SPLIT).forEach((bit, i) => {
       if (bit === "") return;
       out.push(i % 2 === 1 ? { text: bit, doubt: false }          // a space: never coloured
                            : { text: bit, doubt: set.has(w++) }); // a word: coloured if the model doubted it
     });
     return out;                                        // joined back together = the exact text (never changed)
   }
   ```
3. **Safety:** the words are never changed or hidden: a test puts the pieces back together and compares letter for
   letter. If the model's pieces don't make exactly the text (cut off, changed), nothing is coloured: never guess.
   A word number past the end of the line is dropped in Python, Rust and the screen. Word, PDF and subtitles stay
   plain (U7). Privacy: the marks are made on the laptop from the model's own numbers; nothing is sent.
4. **How it looks:** `docs/img/transcriber_marks_light_1280.png` (and `_dark_`, `_390`):
   ```
   ▶ 0:13  Speaker 2  تمام، استخدم الألواح 1.2 × 1.2 متر [ومتبدأش] الرفع ...   ← one coral, underlined word
  ┃▶ 0:21  Hany       OK, I'll send the photos in 10 minutes                ← thin coral edge, no fill
   ```
5. **Practice task:** in `transcriber.ts` change `SPLIT` to `/(\s+)/` and run
   `npx vitest run tests/transcriber.test.ts`. Read which test fails and why (the hidden U+FEFF / U+0085), then
   put it back.
6. **Terms:** token / قطعة من الكلمة (الموديل بيكتب بيها) · probability / احتمال (الموديل متأكد قد إيه) ·
   whitespace / المسافات (أي علامة بتفصل بين كلمتين) · index / رقم الكلمة في السطر · shared component / جزء مشترك
   (نفس الكود في كل الشاشات) · held-out set / حالات جديدة ماشفناهاش وإحنا بنظبط


## Lesson 86 — A waiting list that never loses or repeats a question (قائمة انتظار مابتضيعش ولا بتكرر سؤال)

1. **Analogy:** a site clerk with a notebook. When the office phone line is down, he writes every request in the
   book ("waiting"). When the line is back, he calls them in, oldest first, ticks "sent", and when the office
   answers he ticks "done". He never writes the same request twice, and a request the office already answered is
   never sent again. **Real:** the phone keeps a queue (قائمة انتظار). Each item has an id and a state:
   waiting → sent → done, or failed (then "Try again" puts it back to waiting). The laptop keeps a list of ids it
   has already handled (`queue::Seen`), so a voice note sent twice after a bad connection is written **once**.
   The phone also keeps a saved copy of your chats and the libraries you tick ("Kept on the phone", Settings →
   Phone), so you can read and search them with no connection.
2. **Key code** (`app/desktop/src/phoneMode.ts`):
   ```ts
   export function step(q: Queue, ev: QEvent): Queue {
     if (ev.e === "add") {
       if (q.items.some((i) => i.id === ev.item.id)) return q;            // added twice → kept once
       return { ...q, items: [...q.items, { ...ev.item, state: "waiting" }] };
     }
     const it = q.items.find((x) => x.id === ev.id);
     if (!it) return q;                                                   // unknown id: change nothing
     if (ev.e === "delivered" && it.state === "waiting") /* → sent */;
     if (ev.e === "done" && (it.state === "waiting" || it.state === "sent")) /* → done, once */;
     if (ev.e === "retry" && it.state === "failed") /* → waiting again */;
     // any other event (e.g. "delivered" after "done") is ignored: states never go backwards
   }
   ```
3. **Safety:** nothing is lost (the list is saved in the phone's storage, wrapped in try/catch), nothing is done
   twice (ids, on both sides), and states never go backwards (a test throws 10,000 random event orders at it).
   Voice file names from the phone are cleaned on the laptop (no folders, no "..", sound types only, Windows
   device names like `CON` get a `_`), so a phone can't write outside `data/phone/voice`. The saved copy on the
   phone holds only the libraries you ticked, and its size is shown before you tick (e.g. 96.9 MB). Privacy: it
   all goes laptop ↔ phone over the paired, encrypted link; nothing goes to the internet.
4. **How it looks:** `docs/img/phoneapp_queue_done_light_390.png`, `phoneapp_libs_offline_dark_390.png`,
   `phone_keep_light_1280.png`:
   ```
   [No connection]  Laptop not reachable — you can still read saved chats and libraries (updated 17:20)
   🔔 3 voice notes written · 1 answer ready   OK
   💬 "Load at 12 m?"                       done
   🎙 Voice note · GC-15 ground check · 1:12  done
   ```
5. **Practice task:** in `phoneMode.ts` delete the line `if (q.items.some(...)) return q;` and run
   `npx vitest run tests/phoneMode.test.ts`. Read which test fails ("added twice"), then put it back.
6. **Terms:** queue / قائمة انتظار · id / رقم مميز لكل حاجة · state / الحالة (مستني، اتبعت، خلص) ·
   offline / من غير نت · sync / مزامنة (نخلّي النسختين زي بعض) · idempotent / تتعمل مرة واحدة حتى لو اتبعتت مرتين ·
   signing key / مفتاح توقيع (بيثبت إن النسخة جاية مننا)


## Lesson 87 — One shortcut from any program, and two chats that got the same name (اختصار واحد من أي برنامج، وشاتين خدوا نفس الاسم)

1. **Analogy:** a doorbell that rings in your office wherever you are in the building. The building (Windows)
   gives each bell button to one office only: if another company already has "Ctrl+Alt+Space", you can't have it,
   and you should be told, not left pressing a dead button. **Real:** the app asks Windows for the keys with the
   official Tauri plugin `tauri-plugin-global-shortcut` (pinned 2.4.1, MIT/Apache). Pressing them opens a small
   window of its own (the ask box) over Excel; Esc, the keys again, or a click outside hides it. One shared place,
   `src-tauri/src/shortcut.rs`, decides which keys can be used (Windows' own like Alt+Space and Win+L, and the ones
   every program uses like Ctrl+C, are refused with a reason) and keeps the choice in `shortcut.json`. Closing the
   main window now leaves the app running by the clock, so the shortcut keeps working; its menu there has Quit.
   **The bug it found:** the window, the phone and the ask box each keep their own list of chats on the same folder.
   Each counted new chats on its own, so two chats made in the same millisecond got the same name, and the second
   one overwrote the first. Now one counter is shared by all of them, and a name already on disk is never used.
2. **Key code** (`app/desktop/src-tauri/src/shortcut.rs`, `set_keys`):
   ```rust
   let k = Keys::parse(text).map_err(String::from)?;   // the rules first: "apps_use", "windows_uses", ...
   if let Some(old) = g.1.take() { self.reg.unregister(&old); }   // give the old keys back to Windows
   match self.reg.register(&k) {                         // ask Windows for the new ones
       Ok(()) => { g.1 = Some(k.clone()); g.0 = Saved { keys: k.text(), on: true }; /* save */ }
       Err(_) => {                                       // another program holds them
           if let Ok(old) = Keys::parse(&g.0.keys) {     // take the old keys again,
               if self.reg.register(&old).is_ok() { g.1 = Some(old); }   // so a working shortcut keeps working
           }
           return Err("taken".into());                  // and the screen says so
       }
   }
   ```
3. **Safety:** a refused change never loses working keys (a test runs 2,000 random changes while other programs take
   and free keys). The app never holds two shortcuts. The ask box never reads what you copied or what is on the
   screen (S8), and nothing is sent anywhere: the question goes to the same local models, and is saved as a normal
   chat on the laptop. The settings recorder keeps the keys to itself (they don't also open the Ctrl K bar).
4. **How it looks:** `docs/img/askbox_answer_light.png` / `_dark`, `shortcut_settings_*`, `shortcut_taken_*`,
   `shortcut_change_*`:
   ```
   ┌ Excel: Lift plan ─────────────────────────────┐
   │   ┌───────────────────────────────────────┐   │
   │   │ الحمولة 12.5 طن ... نسبة كام؟           │   │   ← you typed this after Ctrl+Alt+Space
   │   │ الإجمالي 14 طن ... 14 ÷ 17.5 = 80٪       │   │   ← the answer, sums by code
   │   │ Enter: ask · Esc: hide   [Open in the app]│   │
   │   └───────────────────────────────────────┘   │
   └───────────────────────────────────────────────┘
   ```
5. **Practice task:** in `shortcut.rs` change `(k.key == "Space" || k.key == "F4")` to `(k.key == "F4")` and run
   `cargo test --test shortcut`. Read which test fails (Alt+Space, Windows' window menu), then put it back.
6. **Terms:** global shortcut / اختصار شغّال في أي برنامج · register / نحجز المفاتيح من ويندوز · tray icon / أيقونة جنب
   الساعة · focus / الشباك اللي إنت شغّال فيه دلوقتي · id collision / اسمين زي بعض لحاجتين مختلفتين · atomic counter /
   عدّاد مشترك مابيتلخبطش لو اتنين عدّوا في نفس اللحظة


## Lesson 88 — Arabic through a pipe on Windows (العربي في "الماسورة" على ويندوز)

1. **Analogy:** two people pass notes through a window. One writes in Arabic letters; the other reads with an
   English-only alphabet card and either stops ("I can't read this") or copies nonsense. Both need the same card:
   UTF-8. **Real:** the app talks to its Python helpers (library, Transcriber, PDF, files, maths, the code box) through
   a pipe (ماسورة: the helper's input and output). On Linux pipes are UTF-8; on Windows Python uses the old cp1252
   card, so any Arabic answer crashed ("charmap can't encode") or came back garbled. Our tests run on Linux, so only
   the Windows build saw it. The app had also asked for UTF-8 with a setting (PYTHONIOENCODING), but `-I` (the
   safety switch that ignores the user's own Python folders) also ignores such settings. Now every helper starts
   through **one** function, `code_tool::py_cmd`, which passes `-X utf8`, a switch `-I` doesn't ignore.
2. **Key code** (`app/desktop/src-tauri/src/code_tool.rs`):
   ```rust
   pub fn py_cmd(python: impl AsRef<std::ffi::OsStr>) -> std::process::Command {
       let mut c = std::process::Command::new(python);
       c.args(["-X", "utf8", "-I"]);   // UTF-8 pipes, and nothing planted in the user's folders can load
       c
   }
   // every helper: let mut cmd = crate::code_tool::py_cmd(&self.python); cmd.arg(&self.script);
   ```
3. **Safety:** `-I` is kept, so nothing changes in what Python may load. A test (`tests/python_utf8.rs`) makes a
   Windows-like Latin-1 setting on Linux and shows Arabic and ✓ come back exactly with `py_cmd`, and fail the old
   way. A second test reads the app's code and fails if any helper is started without `py_cmd`, so the old way can't
   come back. Nothing about Ali's data changes; it only stops answers from being lost on Windows.
4. **How it looks:**
   ```
   before (Windows):  app ──"الحمولة…"──► helper ──✗ UnicodeEncodeError (cp1252)
   after:             app ──"الحمولة…"──► helper (-X utf8) ──"الإجمالي 14 طن … ✓"──► app
   ```
5. **Practice task:** in `code_tool.rs` remove `"-X", "utf8",` and run `cargo test --test python_utf8`. Read the two
   failures, then put it back.
6. **Terms:** pipe / ماسورة (الطريق اللي البرنامجين بيكلّموا بعض منه) · encoding / ترميز (كارت الحروف) ·
   UTF-8 / الترميز اللي بيكتب كل اللغات · cp1252 / ترميز ويندوز القديم (إنجليزي وأوروبي بس) · locale / إعدادات
   اللغة في الجهاز · regression test / اختبار بيمنع الغلطة ترجع


## Lesson 89 — (archived, replaced by N-E, Lesson 85) Marking the doubtful word inside a "not sure" line (الكلمة المشكوك فيها)

> Archived 2026-12-08: Ali's later OK was N-E (Lesson 85). The code is in `archive/notsure-aw/`.

**1. What we built and why.** Think of a teacher marking an exam. A red line in the margin says "something here
is wrong"; a circle around one word says **where**. The coral line (A) was the red margin. Now the app also
circles the 1 or 2 words the speech model (موديل الكلام) was least sure of (W), so you press ▶ and listen for that
word only. The model gives every piece of a word a chance (احتمال); a word's chance is its weakest piece; the two
lowest words under 75 % get the mark. Plain lines get nothing. Saved Word/PDF/SRT files don't change.

**2. The key code** (`app/sidecar/transcribe/transcribe.py`):
```python
def word_scores(toks):
    for tok, lp in toks[k + 1:]:                    # only the words after <asr_text>
        if tok in END_TOKENS: continue              # "end of answer" is not a word
        if not out or tok.startswith((" ", "Ġ")):   # a space starts a new word
            out.append([tok.replace("Ġ", " ").strip(), lp])
        else:                                       # no space: same word, keep its weakest piece
            out[-1][0] += tok; out[-1][1] = min(out[-1][1], lp)

def doubt_words(text, scored):
    if not scored or len(scored) != len(text.split()):
        return []                                   # words don't line up: no mark beats a wrong mark
    low = sorted(range(len(scored)), key=lambda i: scored[i][1])[:DOUBT_MAX]   # the 2 lowest
    return sorted(i for i in low if scored[i][1] < DOUBT_CUT)                 # … under 75 %
```
Rust (`transcriber_desk.rs` `lines_from`) keeps the marks only for coral lines, at most 2, never past the last
word. The screen (`transcriber.ts` `lineParts`) cuts the line into words and wraps the marked ones in `<mark>`.

**3. Safety.**
- *A mark on the wrong word* would send you to the wrong place. If the model's words and the text don't line up
  one-to-one, nothing is marked. On 428 real clips they lined up 171/171.
- *Old saved recordings* have no marks and open exactly as before (`doubt` is left out when empty).
- *Your text is never changed.* The 10,000-case screen test joins the pieces back and checks they equal the line.
- *Measured before building (NS-U6).* Picked on 300 clips, checked once on 428 never-seen clips: in 90.2 % of the
  wrong coral lines, a mark is on the real mistake.

**4. How it looks.**

![word mark, light](img/transcriber_doubt_light_1280.png)
![word mark, dark, phone width](img/transcriber_doubt_dark_390.png)

**5. Practice.** In `transcribe.py`, change `DOUBT_MAX = 2` to `1`, then run `python3 -I test_doubt.py 1 2000`
from `app/sidecar/transcribe`. It fails. Look at `expect()` in `test_doubt.py`: it writes Ali's pick (2 words,
75 %) by hand instead of reading `T.DOUBT_MAX`. Why is that safer? Put it back to 2.

**6. New terms.**

| English | Egyptian Arabic |
|---|---|
| token (piece of a word) | توكن (حتة من الكلمة) |
| log-probability (the model's chance, as a log) | لوغاريتم الاحتمال (فرصة الموديل إنه صح) |
| word mark | علامة على الكلمة |
| line up / alignment | ترتيب الكلمات قصاد بعض |
| held-out set | مجموعة اختبار ما شافهاش قبل كده |

## Lesson 90 — The phone app: a notebook that keeps working with no signal (تطبيق الموبايل اللي بيشتغل من غير شبكة)

**1. What we built and why.** Think of a site engineer with a notebook and a messenger. He writes his questions
and voice notes in the notebook even with no signal; when the messenger reaches the office, he hands over the
pages **in order**, and the office stamps each page so it is never answered twice. The office sends back answers,
and a copy of the files he asked to keep, so he can read them on site. The phone app works the same: the phone
keeps everything in its own folder (مجلد التطبيق), a waiting list (قائمة الانتظار) sends when there is a line, and the
laptop's models answer in the **same chat** as the laptop's window.

**2. The key code** (`app/phonelink/src/phone_side.rs`, `pump`, shortened):
```rust
if due_sync {                                         // every minute: the laptop's chats + library list
    if let Ok(r) = send(json!({ "t": "sync" })).await { line = Line::Connected; core.lock().unwrap().on_sync(r, now); }
}
loop {
    let next = core.lock().unwrap().next_send(now);   // oldest waiting item whose wait is over
    let Some((id, body)) = next else { break };
    let r = send(body).await;                         // through the encrypted link (or a test's pretend laptop)
    let failed = r.is_err();
    core.lock().unwrap().on_reply(&id, r, now);       // done → answer kept; failed → wait 5 s, 10 s … 5 min
    if failed { break; }                              // no line: the rest waits for the next round
}
```
- The lock (`core.lock()`) is taken and let go on the same line, never held while waiting for the network.
- Every item has its own id; the laptop keeps the ids it did (Lesson 81), so a lost reply never means twice.

**3. Safety.**
- *Lost or doubled work:* 10,000 random days (no signal, replies lost after the laptop did the work, a busy laptop,
  the phone restarted) + 10,000 never-seen days: every question answered exactly once, in the right chat, every
  voice note written once. With the laptop's "never twice" switched off for a moment, 105 of 300 days failed:
  the test really catches it.
- *Damaged files:* a broken saved file is put aside (`.bad`), never deleted, and the rest still opens.
- *Privacy:* everything stays on the phone and the laptop; the link is encrypted, and only a phone you allowed
  (QR + Allow + 4 emojis) is answered. The phone's key is made on the phone and never leaves it.
- *Two builders, one app (2026-12-08):* two sessions built phone parts at the same time. We kept ONE of each:
  the laptop's way of answering (`voice` → `result`, `sync` with libraries by name), the phone's core above, and
  one phone screen (`MobileApp.tsx`, now with the other design's home tiles and waiting list). The extra copies
  are in `archive/phone-dup-main/` and `archive/phone-ui-example/`. A contract test
  (`tests/phone_requests.rs` `the_phone_app_and_the_laptop_agree`) runs the phone's core against the real laptop
  code, so if one side changes its words, a test fails before Ali sees it.
- *A real bug the test found in the test itself:* taking the same lock three times in one line froze it (0 % CPU).
  Lesson: look at CPU before waiting longer.

**4. How it looks.**

![phone home](img/mobile_home_light_390.png)
![phone chats](img/mobile_chat_light_390.png)
![phone voice notes, dark](img/mobile_voice_dark_390.png)

**5. Practice.** In `tests/phone_side.rs`, change `0 | 1 => Net::Down` to `0..=5 => Net::Down` (no signal much
more often). Run `PS_N=500 cargo test --release --test phone_side phone_days -- --nocapture`. Does it still pass?
Why? (Hint: look at the 60 rounds "then a good line for a while".)

**6. New terms.**

| English | Egyptian Arabic |
|---|---|
| offline copy | نسخة محفوظة على الموبايل |
| waiting list / queue | قائمة الانتظار |
| round (one try to send everything) | لفّة إرسال |
| deadlock (waiting for yourself) | قفل مستني نفسه |
| app data folder | مجلد بيانات التطبيق |
| contract test (both sides agree) | اختبار اتفاق الطرفين |

## Lesson 91 — Scanning the laptop's QR with the phone camera (مسح كود QR بكاميرا الموبايل)

**1. What we built and why.** Like a hotel key card: the first time, the front desk (the laptop) prints a card
(the QR) and you hold it to the door (the phone camera); after that, a short PIN (the 6-digit code) is enough.
The phone's connect screen now has one gold button, **Scan the laptop's QR code**, that opens the camera; what
it reads goes to the same pairing code as before (Lesson 80), and the laptop still asks Ali to press **Allow**
and compare the 4 emojis. If something goes wrong, the screen says why in plain words.

**2. The key code** (`app/desktop/src/mobile.ts`):
```ts
export async function mScan(): Promise<string> {
  if (!inTauri()) return "SUPERAPP1-" + "ab".repeat(32) + "-" + "cd".repeat(32); // preview: a sample QR
  try {
    const p = await invoke<{ camera: string }>("plugin:barcode-scanner|request_permissions");
    if (p?.camera !== "granted") return "camera";          // no camera permission → its own message
    const r = await invoke<{ content: string }>("plugin:barcode-scanner|scan", { windowed: false, formats: ["QR_CODE"] });
    return r?.content ?? "";                               // "" = Ali pressed back
  } catch { return ""; }
}
```
- The camera part is Tauri's own plugin (`tauri-plugin-barcode-scanner` 2.5.3, Apache-2.0 OR MIT), added only for
  phone builds, so the laptop app does not grow.
- `pairWhyKey` turns every failure into one of four lines that exist (a test checks each one).

**3. Safety.** The camera is used only after Ali presses the button, and the phone asks his permission first.
Nothing from the picture is kept: only the text of the code is read. A scanned code alone connects nothing: the
laptop must still show the code, and Ali must press Allow and see the same 4 emojis on both screens.

**4. How it looks.**

![phone connect screen](img/mobile_connect_light_390.png)
![phone connect screen, dark](img/mobile_connect_dark_390.png)

**5. Practice.** In the browser, open the app with `?phone&line=unpaired`. Type `123456` and press Connect: which
message shows, and why? Then press the scan button (in the preview it uses a sample QR): what changes?

**6. New terms.**

| English | Egyptian Arabic |
|---|---|
| camera permission | إذن الكاميرا |
| scan | مسح / سكان |
| plugin (an add-on part) | إضافة |
| first time only | أول مرة بس |

## Lesson 92 — "Wi-Fi at home, tunnel away": how the app knows which way it went (الواي فاي في البيت والنفق برّه)

**1. What we built and why.** Think of a parcel: when you hand it to your neighbour yourself, it went *straight*;
when it goes through the post office, it went *through a middleman*. The phone link works the same: at home the
phone talks **straight** to the laptop over the Wi-Fi; away, the packets go through a relay (a sealed tunnel).
Now both screens say which: the phone shows "Connected · Wi-Fi · PX13" or "Connected · tunnel · PX13", and the
laptop's status bar shows "📱 Phone: Wi-Fi" or "📱 Phone: tunnel" while the phone was heard from in the last
2.5 minutes.

**2. The key code** (`app/phonelink/src/link.rs`, `way_of`):
```rust
pub fn way_of(paths: impl IntoIterator<Item = iroh::TransportAddr>) -> &'static str {
    let home = |ip: IpAddr| match ip {
        IpAddr::V4(a) => a.is_private() || a.is_link_local() || a.is_loopback(),   // 10.x, 192.168.x, 169.254.x …
        IpAddr::V6(a) => match a.to_ipv4_mapped() {                               // an IPv4 address dressed as IPv6
            Some(m) => m.is_private() || m.is_link_local() || m.is_loopback(),
            None => a.is_unique_local() || a.is_unicast_link_local() || a.is_loopback(),
        },
    };
    let any_home = paths.into_iter().any(|p| matches!(p, TransportAddr::Ip(sa) if home(sa.ip())));
    if any_home { "wifi" } else { "tunnel" }                                     // relay, or straight over the internet
}
```
- It looks at the connection's open paths **after** the answer, because the straight path often opens a moment
  after the first packets (which go through the relay).

**3. Safety and a real bug found.** The label is information only: it never changes who may connect. While
building it we found a real bug: the phone runs a round every 5 s but checks in with the laptop only every
minute, and a round that sent nothing said "no line", so the phone would have shown "No line" most of the time
while connected. Fixed in the one shared place (`pump` now says `Quiet` when it sent nothing, and the screen keeps
what it showed); the 10,000-day test now checks that every round that sent nothing says `Quiet`.
Tests: `way_of` 10,000 random path sets + held-out 10,000, 0 wrong (the right answer is worked out from the
address ranges written by hand); with one range removed on purpose, 505 cases failed, so the test bites. The real
link test checks "wifi" on both ends. Laptop status bar: 10,000 + held-out 10,000 device lists, 0 wrong.

**4. How it looks.**

![laptop status bar, tunnel](img/phone_bar_tunnel_light.png)
![laptop status bar, Wi-Fi, dark](img/phone_bar_wifi_dark.png)

**5. Practice.** Is `192.168.1.20` "wifi" or "tunnel"? And `172.32.0.1`? Check your answer in `tests/way_of.rs`
(look for "just outside 172.16/12").

**6. New terms.**

| English | Egyptian Arabic |
|---|---|
| direct path | طريق مباشر |
| relay (middleman server) | سيرفر وسيط |
| private address (home network) | عنوان داخلي (شبكة البيت) |
| status bar | شريط الحالة |

## Lesson 93 — Photos and files from the phone: one question per batch, smaller copies away (الصور والملفات من الموبايل)

### 1. What we built and why
**Everyday picture:** think of a site engineer who hands the office a pile of photos. He says once: "make these a report for Ahmadi GC-15". He doesn't explain each photo. When he's far away he sends small prints by courier. The full-size negatives come later, when he's back at the office. The office files each photo in the site's folder. It makes the report once all the photos are in, and makes it again with the sharp originals once they arrive.

**The real thing (Ali's PF1–PF9):**
- **Phone:** 📷 Photos → take or pick → type the site name once → choose **Ask about it · Site report · Library · Just save**. The last choice for that site is offered first.
- **Away (tunnel / التانل):** only a smaller copy goes, 2048 px, about 3.1 MB instead of 14.4 MB. Files over 5 MB wait. One button, "Send all now on 4G", sends everything at once.
- **At home on Wi-Fi:** the originals follow at full size.
- **Laptop (`phone_inbox.rs`):** each photo is kept in `Documents › Super App › Phone › <date> <site>` as "01 name", "02 name"… When the last photo arrives, the choice is done once:
  - **Report:** a PDF with a cover page and one page per photo, with its time and place under it.
  - **Library:** the same PDF is added to library "Sites", and the scanned-pages reader reads its words.
  - **Save:** the photos are only kept.
  - **Ask:** the photos are kept, and the phone is told the picture model isn't there yet.
- **When the originals arrive:** the PDF is made again, once.
- **Files:** a picked file goes to `Phone › Files` and is never put over another file. Files the laptop makes in a chat asked from the phone come back with the answer and stay on the phone (B4).

### 2. The key code
```rust
// phone_inbox.rs: when is the batch's choice done?
let complete = b.photos.len() as u32 == b.n;                 // every photo is here (copy or original)
let all_full = b.photos.iter().all(|p| p.full);              // no smaller copy left
if complete && (b.note.is_empty()                            // first time: do the choice
    || (all_full && !b.made_full                             // or: the originals just finished arriving…
        && matches!(b.choice.as_str(), "report" | "library"))) {  // …and there is a PDF to remake
    b.note = act(b, mk);                                     // make the report / add to Sites / save
    b.made_full = all_full;                                  // never a third time
}
```
- `complete`: a smaller copy counts as "here". Ali gets his report while still on site.
- `made_full`: remembers that the PDF was made from the originals, so nothing makes it again.
- `act`: the only place that runs the choice. The phone only shows its note ("Site report made: …").

### 3. Safety
- **Nothing opens or runs by itself.** Arrived files are only saved. "Open" is never offered for a file that could run a program (.exe, .bat, .lnk, .js, .ps1 …), only "Open folder". The laptop checks this again (`may_open`), so a changed screen can't get around it. A 10,000-case test checks it; a broken list fails 273 cases.
- **Names from the phone are made safe.** No folders ("../../"), no Windows-forbidden characters, no hidden direction marks, no device names like CON. Nothing the user typed is lost: "Giza/plant" becomes "Giza plant". This was a real bug the test found: it used to become just "plant".
- **The screen never sends a path.** Open, Add to library and Save find the row by its id, and only inside `Documents › Super App › Phone`.
- **Mobile data:** originals and big files wait for Wi-Fi unless Ali presses "Send all now on 4G".
- **Size:** at most 22 MB per file, and 60 photos per batch (one report). Bigger is refused before it is read.
- **Nothing is sent twice:** the same request again (a lost reply) gets the same answer back.

**A bug that showed only 4 times in 40,000 test days:** when the line came back, the phone made every waiting item "ready now" in memory, and saved it only when the item was sent. A big file waiting for Wi-Fi isn't sent, so a restart brought back its old retry time. The fix is one line in the shared place: save whenever "line back" changes something. Lesson: a rare failure is still a real bug. Make its message say exactly what differs, then run enough cases to catch it again.

### 4. How it looks
`docs/img/mobile_photos_light_390.png` (site name + 4 choices), `mobile_home_dark_390.png` (waiting list, "Send all now on 4G (22.8 MB)"), `mobile_files_dark_390.png`, `mobile_backs_light_390.png` (files that came with the answer), and the laptop's `phone_arrived_light_1280.png` / `phone_arrived_dark_390.png`.
```
phone: 📷 6 photos ─ site "Ahmadi GC-15" ─ 📄 Site report
   away:  6 smaller copies 3.1 MB ──tunnel──▶ laptop: Phone/2026-12-08 Ahmadi GC-15/01…06 + report.pdf
   home:  6 originals 14.4 MB ─────Wi-Fi───▶ laptop: photos replaced, report made again (once)
```

### 5. Practice task for Ali
Take 3 photos on the phone (once the APK is on it). Type the site "Test yard" and choose **Just save**. On the laptop, open Settings › Phone link › Arrived from the phone and press **Open folder**. Check that the photos are named 01, 02, 03. Then do it again with **Site report**. Is the second batch remembered with "Site report" as the first choice?

### 6. New terms
| English | Egyptian Arabic |
|---|---|
| batch (of photos) | دفعة صور |
| smaller copy | نسخة أصغر |
| original | الأصل |
| mobile data (4G) | باقة النت / الفور جي |
| waiting list | قايمة الانتظار |
| executable file | ملف بيشغّل برنامج |
| file name made safe | اسم ملف آمن |

## Lesson 94 — Whose code is inside the app, and is it safe to sell? (كود مين جوّه البرنامج، وينفع نبيعه؟)

1. **Analogy:** a builder uses bricks from many factories. Each brick carries a stamp: "free, just keep my name on
   it" (MIT), "free, keep my name and my notice" (Apache), or "free only if your whole building is free too"
   (GPL). Before selling the building, someone walks through it, reads every stamp, and pins a list in the lobby.
   **Real:** the Windows app is made of 443 open-source parts: 421 Rust crates, 15 Python parts, 6 screen
   packages and the llama.cpp engine. `scripts/licences.py` finds every part the installer really ships, reads
   each part's own licence file (Python wheels are downloaded by their pinned address and their fingerprint
   (SHA-256) is checked first), and writes `app/desktop/public/licences.json`. That file feeds the "Open-source
   licences" screen. Today: 443 parts, 0 not safe.
2. **Key code** (`scripts/licences.py`, the safety rule):
   ```python
   # "MIT OR Apache-2.0": one safe choice is enough        → safe
   # "Apache-2.0 AND BSD-3-Clause": every part must be safe → safe
   # "GPL-2.0 WITH Classpath-exception": GPL decides        → NOT safe
   # "MIT/Apache-2.0" (old spelling) means OR; unknown words → NOT safe
   def safe(expr): ...                 # a small reader of these sentences (SPDX expressions)
   def problems(doc):                  # every part that is not safe, or ships no licence text
       ...
   # python3 scripts/licences.py --check   → fails if the list is out of date or anything is not safe
   ```
3. **Safety:** money and law. One GPL part could force the whole app to be given away, so the check fails on
   GPL, AGPL, SSPL, "non-commercial" (CC-BY-NC) and BUSL, and on any word it doesn't know (unknown = not
   safe, never guessed). Downloads are checked by fingerprint, so a changed file can't sneak in. Wheels are kept
   in `.wheels/` (not in git). Tests (`scripts/test_licences.py`): hand-picked examples, 2,500 random licence
   sentences (0 wrong, 76 % different shapes; 10,000 with a new seed: 0 wrong), and a check that the saved list
   matches the app. Breaking the AND rule or the WITH rule makes the tests fail.
4. **How it looks:** the screen is not built yet. Ali picks where it goes (A1–A4) on
   https://claude.ai/artifact/Tr3reGLRxC9Hsggar9DN2q.
   ```
   Cargo.lock + npm + python lock + llama.cpp ──► licences.py ──► licences.json (443 parts, 318 texts) ──► screen
                                                        └── --check: any GPL / unknown? ──► build stops
   ```
5. **Practice task:** run `python3 -c "import sys; sys.path.insert(0,'scripts'); import licences as l;
   print(l.safe('MIT OR GPL-3.0'), l.safe('MIT AND GPL-3.0'))"`. Guess the two answers first.
6. **Terms:** licence / رخصة (شروط استخدام الكود) · open source / كود مفتوح · permissive / رخصة سمحة (خد واستخدم
   واذكر اسمي) · copyleft / رخصة "لازم تفتح كودك إنت كمان" · SPDX / طريقة موحّدة لكتابة اسم الرخصة · checksum
   (SHA-256) / بصمة الملف · dependency / مكتبة البرنامج معتمد عليها

## Lesson 95 — Two ways to end a line, and a phone index (طريقتين لآخر السطر، وفهرس للموبايل)

1. **Analogy:** two typists. One presses Enter and the paper moves up a line ("\n"). The other also pushes the
   carriage back to the left first ("\r\n"), like an old typewriter. Same words on the page, but a strict checker
   comparing letter by letter says the pages differ.
   **Real:** Python on Windows writes "\r\n" at the end of every printed line and every text file; on Linux it
   writes "\n". The code box ran the AI's code fine on Windows, but its output came back as "1176.67\r\n", so 5
   Windows tests failed (run 48187221462). Fixed in the one shared place, the box itself:
   - `runner.py` (inside the box) sets print and text files to "\n" on every computer. A file that asks for its own
     ending (`newline=`) keeps it;
   - `read_capped` (Rust, where the box output is read) turns any "\r\n" left into "\n", as a second net.
   **Second part, the phone index:** like the index at the back of a book. Before, a search on the phone read every
   word of every saved page for each word asked: slow with 50,000 pages. Now the phone builds the index once
   (word → the pages that have it) and a search just looks up the words.
2. **Key code:**
   ```python
   for _s in (sys.stdout, sys.stderr):
       _s.reconfigure(newline="\n")        # print: "\n" on Windows too
   def _open_one_end(file, mode="r", ..., newline=None, ...):
       if newline is None and "b" not in mode and any(c in mode for c in "wax"):
           newline = "\n"                  # text files written by the AI's code: "\n"
       return _open(file, mode, ..., newline, ...)   # newline= given by the code → kept
   builtins.open = io.open = _open_one_end
   ```
   ```rust
   pub fn one_line_end(s: &str) -> String { s.replace("\r\n", "\n") }  // a lone "\r" (progress line) is kept
   ```
3. **Safety:** nothing about the box's walls changed: it still can't reach the internet, other programs or Ali's
   files. Saved files are now the same bytes on Windows and Linux, so the checks (money, totals) see the same text
   everywhere. The phone index gives exactly the same results as before: the test runs the old full search next to
   it on thousands of questions and they must match (a broken index was tried on purpose and caught).
4. **How it looks:**
   ```
   AI's code ──print──► runner.py ("\n") ──pipe──► read_capped ("\r\n"→"\n") ──► chat + checks
   phone: saved pages ──once──► index {word → pages}   question ──► look up 3 words ──► top 10 (0.6 ms)
   ```
   Numbers (this cloud box, not the phone): slowest 5 % of searches at 50,000 pages 176 ms → 0.6 ms; memory
   111.8 → 145.9 MB (the index costs 34 MB at 50,000 pages).
5. **Practice task:** in Python, run `open("a.txt","w").write("x\n")` then `print(open("a.txt","rb").read())`.
   On Linux you see `b'x\n'`. What would Windows show without our fix?
6. **Terms:** line ending / نهاية السطر · carriage return ("\r") / رجوع أول السطر · newline ("\n") / سطر جديد ·
   pipe / الماسورة اللي بيعدّي فيها الكلام بين برنامجين · index / فهرس · reference test / اختبار بنقارن فيه بالطريقة
   القديمة المضمونة

## Lesson 96 — A key that opens one door once (مفتاح بيفتح باب واحد مرة واحدة)

1. **Analogy:** you give a driver a signed delivery note for one parcel. He can deliver that parcel once. If anyone
   changes the address or adds a second parcel, the note no longer matches, and he must come back for a new
   signature. **Real:** the Connections rules (`src-tauri/src/connections.rs`, Ali's OK U1–U9):
   - every app starts **reading only**. Sending is its own switch ("Allow sending (always asks)");
   - the sign-in only asks for sending rights (e.g. `gmail.send`) once sending is allowed;
   - when Ali presses **Send**, the app keeps a fingerprint (SHA-256) of the exact email: from, to, subject, text,
     files. The helper may send only if its email has the same fingerprint, and only once.
   Also fixed today: Python's `pathlib` now works inside the code box. The box refused a Windows-only module
   (`_winapi`) with a "permission" error; Python's own files expect "module not found" for a missing module and
   carry on without it. The module still never loads.
2. **Key code:**
   ```rust
   pub fn press_send(&mut self, card: &Card) -> Result<(), &'static str> {
       if self.may(&card.app, Action::Send) != May::Ask { return Err("sending_off"); }  // switch must be on
       self.approved = Some(format!("{}:{}", card.app, card.print()));               // fingerprint of what Ali saw
       Ok(())
   }
   pub fn take_approval(&mut self, card: &Card, today: &str) -> Result<(), &'static str> {
       match self.approved.take() {                                                  // take() = used up once
           Some(p) if p == format!("{}:{}", card.app, card.print()) => Ok(()),       // the same email: send
           Some(p) => { self.approved = Some(p); Err("changed_since_ok") }           // changed: press again
           None => Err("not_pressed"),
       }
   }
   ```
3. **Safety:** privacy and money. Nothing can leave the PC without Ali's press on that exact email. A changed
   digit in a total (313,745.10 → 318,745.10), an invisible direction mark, or another attachment all need a new
   press. Disconnect removes the sign-in key. Tests: 10,000 random days of use compared with a separate model
   (0 wrong; held-out seed too), and three broken versions were caught (connect gives sending; any email accepted;
   one press sends twice).
4. **How it looks:** `docs/img/connections_cards_*.png`, `connections_table_*.png`, `connections_ask_*.png`.
   ```
   not connected ──sign-in──► reading only ──"Allow sending"──► sending allowed (always asks)
                                                     every send: card ──Send──► fingerprint ──► helper sends once
   ```
5. **Practice task:** in `tests/connections.rs` `small_rules`, add a line that changes only the email's `from`
   after pressing Send, and check that `take_approval` says `changed_since_ok`.
6. **Terms:** permission (scope) / صلاحية · read-only / قراية بس · fingerprint (hash) / بصمة · approval / موافقة ·
   revoke / إلغاء الصلاحية · credential store / خزنة كلمات السر في ويندوز

## Lesson 97 — Reading Excel from the OneDrive folder, with the cell for every number (إكسل من فولدر ون درايف، ومع كل رقم الخانة بتاعته)

1. **Analogy:** a librarian who may only take books from one shelf in your office. When you ask for a price, they
   bring the page and point at the exact line: "file Price list 2026, sheet Cranes, cell C2". If someone asks for a
   book from the next room, the answer is no. **Real:** OneDrive already copies your files onto the laptop (the
   OneDrive folder), so the Super App reads Excel from there, with no Microsoft registration, no sign-in and no
   internet (Ali's OK2, X1–X5). The new chat tool `excel_folder` (Rust, `src-tauri/src/excel_folder.rs`) can:
   - **find** words or numbers in every sheet, giving each hit's row with its cell names and the sheet's column titles;
   - **list** the files, newest first;
   - **read** one sheet.
   Code's number check (AI1) then compares every number in the answer with what was read.
2. **Key code** (the folder guard, in the one shared place):
   ```rust
   pub fn resolve(folder: &Path, name: &str) -> Result<PathBuf, &'static str> {
       let name = name.trim().replace('\\', "/");
       if rel.is_absolute() || name.contains(':') { return Err("outside_folder"); }      // C:\…, /etc/…
       if rel.components().any(|c| !matches!(c, Component::Normal(_))) { return Err("outside_folder"); } // .., ./
       if !is_sheet(&file_name) { return Err("not_a_spreadsheet"); }                    // ~$ temp, .docx, hidden
       // every step must be a real folder or file, never a link (a link could point anywhere)
       let real = std::fs::canonicalize(&path)?;
       if !real.starts_with(&root) { return Err("outside_folder"); }                     // the last wall
       Ok(real)
   }
   ```
3. **Safety:** privacy. Only spreadsheets inside the chosen folder can be opened; links, "..", full paths, Office
   temp files and hidden folders are refused. Read only: nothing in the folder is changed. Tests:
   - 10,000 tricky names at two seeds, 0 wrong; a guard that followed links was caught;
   - in the chat, a wrong number (65,100 instead of 61,500) is caught and the AI answers again.
4. **How it looks:** `docs/img/connections_cards_*.png` (the Excel card: "reading the folder", the folder, the
   newest files, Choose another folder…). In the chat, under the answer:
   ```
   📗 Read from your Excel files (1 places):
      Price list 2026.xlsx › Cranes › A2   [Open]
   ```
5. **Practice task:** in `tests/excel_folder.rs`, add a name like `Prices/../Price list 2026.xlsx` to the hand-made
   checks and predict what `resolve` says before you run it.
6. **Terms:** folder / فولدر (مجلد) · sync / مزامنة (نسخ الملفات على اللابتوب أوتوماتيك) · symlink / اختصار بيشاور على
   مكان تاني · cell reference / اسم الخانة (زي C2) · column titles / عناوين الأعمدة · read only / قراية بس

## Lesson 98 — Names Windows won't accept (أسامي ويندوز مش بيقبلها)

1. **Analogy:** a post office that refuses some addresses ("NUL Street", or one ending in a blank). Better to check the
   address at your own desk than to have the parcel bounce. **Real:** the Windows build (run 48304601498) found that
   unpacking a zip with a folder named `NUL` or a name of only a space gave a raw Windows error ("The directory name is
   invalid") instead of a clean "refused". Linux allows these names, so only Windows showed it. One shared rule now
   (`src-tauri/src/winname.rs`), used by the OCR pack unpacker and the skills import, refuses them the same way on
   every computer.
2. **Key code:**
   ```rust
   pub fn windows_can_hold(piece: &str) -> bool {
       if piece.is_empty() || piece.ends_with(' ') || piece.ends_with('.') { return false; }  // "a ", "a."
       if piece.chars().any(|c| (c as u32) < 0x20 || "<>:\"/\\|?*".contains(c)) { return false; }
       let base = piece.split('.').next().unwrap_or("").trim_end().to_ascii_uppercase();      // "nul.txt" → "NUL"
       !(["CON", "PRN", "AUX", "NUL"].contains(&base.as_str()) || /* COM1–9, LPT1–9 */ false)
   }
   ```
3. **Safety:** files. A refused name means nothing is unpacked at all (all or nothing), never half a pack.
4. **How it looks:** nothing on screen changes; the pack says "couldn't unpack" instead of a Windows error.
5. **Practice task:** is `COM10` allowed? And `con.txt`? Check with `cargo test --lib winname`.
6. **Terms:** reserved name / اسم محجوز لويندوز · device / جهاز (زي الطابعة) · all or nothing / يا كله يا بلاش

## Lesson 99 — Two cooks, one key (طباخين ومفتاح واحد)

1. **What we built and why.** Analogy: two cooks share one pantry. One is changing the lock while the other reaches for the sugar, and the door is stuck for a second. Real story: the Windows build ran 9 code-box tests side by side. Each start rewrote the permissions (صلاحيات) of the shared Python folder, which walks every file in it. A start that came at that moment failed with "error 2". Now the folder's permissions are given **once per app run, behind a lock** (قفل), and later starts skip that step. Also: Windows names ignore capital letters, so `PRICE LIST.XLSX` *is* `Price list.xlsx`. The Excel test's rule had assumed Linux, so it was corrected openly.
2. **Key code** (`app/codebox/src/windows.rs`; another session wrote the same fix, a little more complete, and we kept theirs):
   ```rust
   static SETUP: Mutex<()> = Mutex::new(());                 // one key for every permission change
   static GRANTED: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new()); // Python folders already given
   let _one = SETUP.lock()...;               // only one start changes permissions at a time
   for d in python_dirs(python)? {
       if !done.contains(&d) { grant(&d, sid, READ | EXECUTE, true)?; done.push(d); } // once per app run
   }
   grant(&b.runner, sid, READ, false)?;      // runner.py is shared too: also behind the key
   grant(dir, sid, ALL, true)?;              // this run's own folder
   ```
   My first version locked only the Python folder; `runner.py`, shared by every run, was still changed by two
   starts at once, which is the likely reason two later runs still went wrong at random.
3. **Safety:** the box gets exactly the same rights as before (read and run Python, nothing more). Only *when* they are given changed. A lock that was dropped by a crash is still usable (`into_inner`), so one failed start never blocks the next.
4. **How it looks:** nothing on screen. A run that used to fail now and then simply works.
   ```
   before: start A ──rewrite folder──▶   start B ──open python ✗ (error 2)
   after:  start A ──lock─rewrite─unlock▶ start B ──(already done)─▶ python ✓
   ```
5. **Practice task:** run `cargo test --test code_chat eight` and read `eight_boxes_at_once_all_start`. What would happen if the lock were removed?
6. **Terms:** race condition / سباق توقيت (حاجتين بيحصلوا في نفس اللحظة) · lock (mutex) / قفل · permissions / صلاحيات · case-insensitive / مش فارق معاه كابيتال ولا سمول.
7. **Same lesson, second time (run 48352972571):** `Wizard.tsx` (the screen) sat next to `wizard.ts` (its data), and `Palette.tsx` next to `palette.ts`. On Windows, `import "./Wizard"` opened `wizard.ts`, so the installer build failed. The data files are now `wizardData.ts` and `paletteItems.ts`, and `scripts/test_file_names.py` fails if two files ever differ only in capital letters again.

## Lesson 100 — A guard at the door for connected tools (حارس على باب الأدوات المتوصلة)

*Parked on branch `ccr-21df769a-tg6aii`, not on main: Ali gave Phase 5 to the helper (Tasks 37–42). It waits for his word.*

1. **Analogy:** a building guard with a list. Visitors who only look around go in. Anyone carrying boxes out (writing,
   sending, deleting) waits until the owner says yes, for that exact box, once. Anyone asking for the safe's code
   (passwords) or the cash drawer (payments) is turned away, whatever their badge says. **Real:** `action_gate.rs`
   decides, for every step the AI wants to take through a connected tool (MCP: GitHub, Supabase, Vercel…) or PC
   control: **Allow** (reading only), **Ask** (write, send, deploy, change a database's shape, delete), or **Refuse**
   (passwords, payments, a server that is off, a write on a read-only server, a folder or app not on Ali's list, and
   everything after the emergency stop).
2. **Key code:**
   ```rust
   if self.stopped { return Verdict::Refuse { why: "stopped" }; }              // the emergency stop beats everything
   let kind = Self::kind(step);                                                // the strictest of name, SQL, labels
   if kind == Kind::Secret  { return Verdict::Refuse { why: "passwords_never" }; }
   if kind == Kind::Payment { return Verdict::Refuse { why: "payments_never" }; }
   if mode == Mode::Off     { return Verdict::Refuse { why: "not_connected" }; } // off until Ali turns it on
   if kind == Kind::Read    { return Verdict::Allow; }                          // unknown is NOT read: it asks
   if mode == Mode::ReadOnly { return Verdict::Refuse { why: "read_only" }; }
   Verdict::Ask { kind, backup: db && matches!(kind, Kind::Delete | Kind::Schema), live: … }
   ```
   A tool's own label ("I only read") can only make a step stricter, never looser: a server could lie.
3. **Safety:** the 10,000-case test found a real hole: `D:\Cranes\..\Windows\system.ini` was treated as inside
   `D:\Cranes`, because Windows-style trailing dots were trimmed before ".." was checked (".." became empty). Now any
   all-dots folder name is refused first. Words inside SQL strings and comments don't count (`SELECT 'drop'` is a read);
   one press is for one exact step (a fingerprint), used once.
4. **How it looks:** no screen yet (the helper's options pages come first). The decision flow:
   `step → stopped? → password/payment? → server off? → folder/app allowed? → read → Allow · else read-only? Refuse : Ask`
5. **Practice task:** in `tests/action_gate.rs` `small_rules`, add `name_kind("wipe_bookings")` and predict the answer
   before running `cargo test --test action_gate`.
6. **Terms:** gate / بوابة · least privilege / أقل صلاحية لازمة · emergency stop / زرار الوقوف الفوري ·
   fingerprint (hash) / بصمة الملف · read-only / قراية بس · path traversal ("..") / الخروج من الفولدر بـ ".."

## Lesson 101 — A seal on a signed PDF, and a diary that can't be rewritten (ختم على الـPDF الممضي، ودفتر محدش يقدر يغيّره)

*Helper Task 44, built by the main session (2026-12-09). Engine only: the PDF app's screen is unchanged.*

1. **Analogy:** after a contract is signed, a notary stamps every page and writes in a bound book "Ali signed pages 3
   and 7 at 10:42". If someone swaps page 5 later, its stamp no longer matches. If someone tears a line out of the book,
   the numbering breaks. **Real:** `app/sidecar/pdf/seal.py` takes a **fingerprint** (SHA-256) of the whole file and
   of each page's real content. `check()` says: `same`, `resaved` (saved again, nothing changed), `metadata_only`
   (only the title or author changed), `changed` (with the page numbers and pages added or removed), or `unreadable`.
   The **audit trail** is a list of lines (created, signed, viewed, sent, verified). Each line carries a key-signed
   fingerprint (HMAC) of itself and the line before it, so a line changed, removed or cut off the end is caught.
2. **Key code:**
   ```python
   if fingerprint(data) == sealed["file"]:           # byte-for-byte the same file
       return {"state": "same", ...}
   now = seal(data)                                  # a fingerprint per page, from its real content
   changed = [i + 1 for i in range(min(len(a), len(b))) if a[i] != b[i]]   # which pages differ (1 = first)
   added, removed = max(0, len(b) - len(a)), max(0, len(a) - len(b))
   if not changed and not added and not removed:     # pages identical: only a re-save or the title changed
       state = "resaved" if now["meta"] == sealed["meta"] else "metadata_only"
   ```
3. **Safety:** a re-save is not called "changed" (that would teach Ali to ignore the warning). Honest limit: a page that
   only *moved* is reported as changed where it now differs. The trail's key stays on the laptop; `compare_digest`
   compares signatures without leaking timing. **Legal:** in Egypt, fully binding e-signatures go through licensed
   providers; this seal is for everyday agreements, and it proves *change*, not *identity*.
4. **How it looks:** no screen yet. Flow: `sign → seal + trail line "signed p.3,7" → later open → check → "Changed
   after signing: page 5"`.
5. **Practice task:** in `test_seal.py`, make a PDF with 3 pages, seal it, add one page, and predict what `check()`
   returns before you run it.
6. **Terms:** fingerprint (hash) / بصمة · audit trail / سجل المراجعة · tamper / تلاعب · HMAC / بصمة بمفتاح سري ·
   metadata / بيانات الملف (العنوان والمؤلف)

## Lesson 102 — Flashcards that come back at the right time (كروت مذاكرة بترجعلك في الوقت الصح)

*Helper Task 46, built by the main session (2026-12-09). Engine only; Turkish practice is the first use.*

1. **Analogy:** a teacher who sees you forgot a word and asks it again tomorrow, but asks a word you know well only
   next month. **Real:** `app/sidecar/learn/cards.py` keeps cards in a small database (SQLite) and uses **FSRS**
   (py-fsrs 6.3.0, MIT, vendored and pinned) to work out each card's next date. Days follow Cairo time, summer time
   included (tzdata). Cards come from a CSV (comma, semicolon or tab; English, Arabic or Turkish headers) or from a
   library page; every answer is saved with the card's state before it, so **undo** puts it back exactly.
2. **Key code:**
   ```python
   before = self.db.execute("SELECT state FROM cards WHERE id=?", (cid,)).fetchone()
   new, _ = self.s.review_card(Card.from_json(before[0]), RATINGS[rating], utc(now))  # FSRS picks the next date
   with self.db:                                    # both writes happen, or neither
       self.db.execute("UPDATE cards SET state=?, due=? WHERE id=?", (new.to_json(), new.due.isoformat(), cid))
       self.db.execute("INSERT INTO reviews(card, rating, at, before) VALUES(?,?,?,?)", (..., before[0]))
   ```
3. **Safety:** no card is lost (the test counts them every day); "again" always comes back sooner than "good";
   fuzzing is off so dates are exact and testable; times are stored in UTC and shown in Cairo time, so the 1-hour
   summer-time jump can't skip or double a day. All data stays on the laptop.
4. **How it looks:** no screen yet. Flow: `CSV / book page → cards → "due today: 12" → again · hard · good · easy`.
5. **Practice task:** import a 3-line CSV of Turkish words, answer one "again" and one "easy", and compare their `due`.
6. **Terms:** spaced repetition / التكرار المتباعد · scheduler / مُجدوِل · due date / ميعاد المراجعة ·
   time zone / المنطقة الزمنية · transaction / عملية واحدة يا تتم كلها يا لأ

## Lesson 103 — A kitchen cutting list worked out by code (قايمة التقطيع للمطبخ بالكود)

*Helper Task 45, built by the main session (2026-12-09). Engine only; the kitchen builder screen comes later.*

1. **Analogy:** a carpenter's notebook: for each cabinet, the sides, bottom, shelves and doors with exact sizes, then
   how many boards to buy. **Real:** `app/sidecar/design/cutlist.py` turns units (base, wall, tall; width, height,
   depth, shelves, doors, drawers) into parts, joins identical parts, and adds up per material: board area, **sheets
   to buy** and **edge banding metres**. It writes a CSV and an Excel file whose totals are real formulas. Inputs can be
   written "60 cm", "0.6 m", "٦٠٠ مم" or "600mm".
2. **Key code:**
   ```python
   t["area_m2"] += p["length"] * p["width"] * p["count"] / 1_000_000          # mm² → m²
   t["band_m"] += (p["band_l"] * p["length"] + p["band_w"] * p["width"]) * p["count"] / 1000
   t["sheets"] = math.ceil(t["area_m2"] * WASTE / (SHEET[0] * SHEET[1] / 1_000_000))  # +15 %, round up
   t["band_buy_m"] = t["band_m"] + t["edges"] * EDGE_TRIM / 1000              # 20 mm extra per edge to trim
   ```
   Exact fractions (`Fraction`), not decimals, so nothing is off by 0.01.
3. **Safety:** every rule is a stated constant at the top (board 18 mm, back 3 mm, door gap 3 mm, sheet 2440 × 1220,
   15 % waste). Honest limit: sheets are "area + 15 %, rounded up", not a real nesting layout, and the file says so.
   The Excel file was checked by the app's own formula checker against the code's totals.
4. **How it looks:** no screen yet. Excel: one sheet per material; columns part, length, width, count, band long, band
   short; totals at the bottom as formulas.
5. **Practice task:** a 60 cm base unit with 1 shelf and 2 doors: write down its parts by hand, then run `cutlist()`.
6. **Terms:** cutting list / قايمة التقطيع · edge banding / الشريط (الحرف) · sheet / لوح · waste allowance / نسبة
   الهالك · formula / معادلة

## Lesson 104 — Tidying a folder without ever losing a file (ترتيب فولدر من غير ما يضيع ولا ملف)

*Helper Task 42, built by the main session (2026-12-09). Engine only; the screen waits for Ali's picks.*

1. **Analogy:** before moving house, you write a list "box 3 → kitchen". You write the list *first*, so if the power
   goes out halfway you know what moved. You never throw anything out, and if the kitchen already has a "pan" you
   label yours "pan (2)". **Real:** `app/sidecar/organizer/organizer.py`: `plan()` lists moves only; `apply()` writes
   the log to disk **before** moving anything and after every move; `undo()` puts each file back only if its
   fingerprint (SHA-256) still matches.
2. **Key code:**
   ```python
   _write(log_path, log)                     # the log is on disk before anything moves
   if st.st_size != m["size"] or st.st_mtime_ns != m["mtime_ns"]:
       m["state"], m["why"] = "skipped", "changed since the plan"
   ...
   os.link(src, dst)     # makes the new name; refuses if the name exists → never overwrites
   os.unlink(src)        # only then the old name goes (Windows: rename, which also refuses)
   ```
3. **Safety:** never deletes, never overwrites ("name (2).ext", ignoring upper/lower case like Windows). Skips with a
   plain reason: gone, changed since the plan, open in another program, name taken, a link. Undo keeps a file where it
   is if something else now has its old name, and says so. 3 broken versions are caught by the test (one overwrites,
   one whose undo overwrites, one that deletes small duplicate files).
4. **How it looks:** the options page (60 files, 900.0 MB): https://claude.ai/artifact/9U56s4NA4YzATRQ5HDEXbc
5. **Practice task:** plan a folder with `a.pdf` and `A.PDF` going to the same place; predict the two new names.
6. **Terms:** plan / خطة · undo log / سجل الرجوع · overwrite / الكتابة فوق ملف · hard link / رابط تاني لنفس الملف ·
   fingerprint / بصمة

## Lesson 105 — "When X happens, do Y", safely (لما يحصل كذا، اعمل كذا… بأمان)

*Helper Task 38, built by the main session (2026-12-09). Engine only; the AI that turns Ali's words into a rule comes later.*

1. **Analogy:** instructions for an office assistant: "When an RFQ email arrives, put it on the board, copy the
   details, remind me in 2 days. If it needs sending money or emailing a customer, ask me first." **Real:**
   `app/sidecar/automation/automation.py`: a rule is `when` + `if` + `do` steps. `check()` refuses a rule where a risky
   step (send, pay, delete, install, post) isn't marked "asks Ali". `dry_run()` shows each step in plain words without
   doing it. `Clock` knows Egypt's Friday–Saturday weekend and the holidays (taken from the app's one date engine in
   `app/tools`, checked by a sync test). `undo()` reverses what it can and says plainly what it can't.
2. **Key code:**
   ```python
   if check(rule): raise ValueError("this rule can't run: ...")       # unsafe rules never start
   for i, s in enumerate(rule["do"], 1):
       line = describe(s, event, clock)                                # the same words the dry run showed
       if s["step"] in ASKS:                                           # send, pay, delete, install, post
           if s.get("asks_ali") is not True or ask(line) is not True:
               log.append({..., "state": "not done (you said no)"}); continue
       undo_info = do(s, event, when)                                  # only now does anything happen
   ```
3. **Safety:** a risky step runs only after Ali's yes for that exact line. "Can't undo step 2 (send_email): it already
   left the laptop" is reported, not hidden. 3 broken versions were tested and caught (a checker that forgets "asks Ali",
   risky steps that run without asking, and the wrong weekend: Saturday + Sunday).
4. **How it looks:** no screen yet. Dry run (the plan's own example, a test): `1. Add “RFQ: Terex AC 100 for Sokhna” to the
   board RFQs · 2. Read crane, tons, site from it · 3. Remind you on Fri 11 Dec 2026, 10:30: Reply to the RFQ ·
   Nothing is done in a dry run.`
5. **Practice task:** write a rule "every first working day of the month at 9:00 → remind me to send invoices" and run
   `dry_run` for January 2027.
6. **Terms:** trigger / الحدث اللي بيبدأ · condition / شرط · dry run / تجربة على الورق · working day / يوم شغل ·
   undo log / سجل الرجوع

## Lesson 106 — "OK the plan once" and passwords only on their own site (أوكي على الخطة مرة واحدة، والباسورد على موقعه بس)

*Ali's picks LC4 + LC1 + LC9 (2026-12-09), added to the action gate (Lesson 100), which Ali kept (PC5).*

1. **Analogy:** a site manager approves the day's work list once in the morning; the crew doesn't knock on his door for
   every bolt. But tearing anything down, sending anything out, or touching the money still needs him. And the office
   key is given to one trusted driver for one building only: not to a building that looks like it, not to the one next
   door. **Real:** `press_plan(steps)` lets one OK cover a plan's ordinary changes (each exactly as planned, each
   once). Delete, send, deploy, database shape, install and settings still ask one by one. `fill_saved_password(url)`
   lets the app's own code (never the AI) type a password Ali asked to save, only on that exact https site.
2. **Key code:**
   ```rust
   pub fn plan_covers(step: &Step) -> bool {
       matches!(Self::kind(step), Kind::Write | Kind::Unknown) && !install_or_settings(step) // ordinary changes only
   }
   if let Some(i) = self.plan.iter().position(|x| *x == p) { self.plan.remove(i); return Ok(()); } // once
   // site_host: "https://" only; no user@host; port 443 only; ASCII letters only (no look-alike "е")
   Some(h) if self.saved.contains(&h) => Ok(h),          // exactly the saved site, not "login." + site
   ```
3. **Safety:** a plan with one refused step (a payment, a folder outside the list) is refused whole. The stop clears the
   plan. A step changed after the OK asks again (its fingerprint differs). The AI asking for a password as a step is
   still refused; the password itself never passes through the gate or the AI (Windows keeps it, encrypted).
   Tests: 10,000 plans + 10,000 password cases, seeds 20261209 and held-out 4242003: **0 wrong** (≈4,000 and ≈320
   shapes); 5 broken versions caught (plan covers deletes, a planned step runs twice, http allowed, a sub-domain of a
   saved site, "user@host" read as the host).
4. **How it looks:** the combined page https://claude.ai/artifact/MKZjAhwGUGcPGQhJ41meZW (LC1, LC4). Flow:
   `plan → Do it (1 OK) → ordinary steps run ✓ · delete/send/install → asks · stop → plan gone`.
5. **Practice task:** in `small_rules_plans_and_passwords`, add `site_host("https://parts.example.com:8443")` and predict
   the answer before running `cargo test --test action_gate`.
6. **Terms:** plan / خطة · approve once / موافقة مرة واحدة · look-alike address / عنوان شبه الأصلي (تقليد) ·
   sub-domain / نطاق فرعي · https / اتصال مشفّر · credential store / خزنة الباسوردات بتاعة ويندوز

## Lesson 107 — Signing a PDF, and knowing later if it was changed (توقيع ملف PDF، وتعرف بعدين لو اتغيّر)

*Ali's combined page SD1–SD6 + SD-OK (2026-12-09), built on the seal engine of Lesson 101.*

1. **Analogy:** when you sign a paper contract, you initial every page, and the office keeps a photocopy in its file.
   Later, if someone hands you "the contract", you lay it next to the photocopy page by page: same, or page 2 is
   different. **Real:** when you save a signed copy, the app keeps a *fingerprint* (بصمة) of every page, plus a record
   line "signed, by Ali, when, which pages" locked with this laptop's own key. The record is kept in the app's data
   (`signed/<id>.json`), never inside the PDF. Opening a PDF, or picking several in **Check PDFs**, compares it page
   by page: green **Same as signed**, coral **Changed after signing: page N**, or "not one you signed". A plain re-save
   (other compression, a new title) keeps the same pages, so it is *not* called changed.
2. **Key code** (`app/sidecar/pdf/signing.py`):
   ```python
   for r in recs:
       if r.get("source") == fp:                      # the unsigned original → "before signing", not "changed"
           return {"state": "before_signing", ...}
   shared = len(set(mine) & set(theirs))              # page fingerprints in common
   need = max(1, (min(len(mine), len(theirs)) + 1) // 2)
   if shared < need: continue                         # under half the pages in common: not this document
   kk = (shared, same_place, at)                      # most pages in common wins; then same order; then newest
   ...
   if n is not None or len(rec["trail"]) < lines:     # the record edited by hand → it can't vouch for anything
       return {"state": "trail_broken", ...}
   ```
   On the screen (`app/desktop/src/sign.ts`): `inkOnly()` removes the paper from a photo. It takes the paper's
   brightness from the photo's edges, keeps anything clearly darker as ink, and treats see-through pixels as white
   paper (the phone's drawing). `fitIn` / `moveRect` / `sizeRect` place, move and resize a signature, never off the
   page and never squashed.
3. **Safety:**
   - Save always makes a new copy, and "(signed 2)" never overwrites "(signed)". That overwrite was an older bug, found
     today and fixed in `out_name`, the one shared naming function.
   - Pressing Save within half a second of a change used to save the copy without it. Also found today; Save now
     first keeps the waiting change (`flushKeep`), and a screenshot check saves at once to prove it.
   - The signature line is only *suggested* ("Put it there?"); nothing is placed without Ali's tap.
   - The law line says plainly that this is not a licensed e-signature.
   - Honest limit: someone with the laptop's files and the key could rewrite a record. The key catches edits by hand,
     not that.
   - Tests:
     - 10,000 match cases (seed 20261209) + 10,000 held-out (4242017): **0 wrong**, 270 shapes. They cover the signed
       copy; edits (re-save, title only, one letter or digit, a page added, removed or turned, a note); the
       record-page copy; the original; an unrelated PDF; a record edited by hand. HARD names (Arabic, upper case,
       extra spaces, "(signed 2)", renamed).
     - 10,000 + 10,000 signature-line placements: 0 wrong.
     - Screen: 10,000 HARD photos (grey paper, shadow, grain, pencil, phone drawings) + a held-out seed: 0 wrong.
     - Mutants caught: no "before signing"; exact-bytes only; the record not checked; the first line instead of the
       last; a fixed ink cut; see-through read as black.
     - Two generator mistakes were corrected openly: a true tie between two signed versions of the same contract
       accepts either one.
4. **How it looks:** `docs/img/sign_placed_light_1280.png` (the signature put on the found line, with its move box and
   resize corner), `sign_same_*` (green line + record), `sign_changed_*` (coral line + "Open the signed copy"),
   `sign_check_*`, `sign_panel_*`, `sign_phone_*`.
   ```
   Sign → "Signature line found on page 2. Put it there?" → [Put it there] → drag / resize → Save
        → contract (signed).pdf  +  record kept in the app  (+ record as last page if ticked)
   Open later → ✓ Same as signed (08-12-2026)   |   ⚠ Changed after signing: page 1  [Open the signed copy]
   ```
5. **Practice task:** in `test_signing.py`, run `python3 -I test_signing.py match 1 300`. Then, in `_stem`, delete
   `" ".join(...split())` and run it again. Which HARD names stop matching, and why?
6. **Terms:** signature / توقيع · fingerprint (hash) / بصمة · seal / ختم · signing record / سجل التوقيع ·
   held-out set / اختبار على بيانات جديدة · threshold / حد فاصل · transparent / شفاف ·
   licensed provider / جهة توقيع إلكتروني مرخّصة

## Lesson 108 — A narrow window keeps what matters (الشباك الضيق بيسيب المهم بس)

1. **What we built and why.** Analogy: a car's dashboard on a small screen shows speed and warnings, not the trip
   computer. On a narrow laptop window (390 px), the status bar had 8 items and they wrapped onto two lines. Ali said
   "do what u see best": now it keeps the engine dot (is the AI working?), the phone link (Wi-Fi or tunnel), the OCR
   progress while it runs and the demo tag. Memory numbers, model count, auto/manual mode and the version step aside
   (they are on the wide window and the Models screen).
2. **Key code** (`src/App.tsx`, `src/styles.css`):
   ```tsx
   <span className="wide">{t(lang, "mem.used", { used, budget })}</span>   // "wide" = only when there is room
   ```
   ```css
   @media (max-width: 760px) {
     .status > * { white-space: nowrap; flex-shrink: 0; }   /* nothing wraps, the phone item never shrinks */
     .status .wide { display: none; }                       /* the details step aside */
     .status .engine, .status .tag { min-width: 0; flex-shrink: 1; text-overflow: ellipsis; } /* these shorten with … */
   }
   ```
3. **Safety:** nothing is lost: hidden items are only hidden, not removed; the wide window still shows all 8 (checked).
4. **How it looks:** `docs/img/status_bar_narrow_light.png`, `status_bar_narrow_dark.png`.
5. **Practice task:** in `scripts/shot_phone.cjs`, find the check that catches wrapping (an item taller than 24 px).
   Remove `white-space: nowrap` from the CSS and run it: which items does it name?
6. **Terms:** media query / شرط حسب عرض الشاشة · wrap / النص ينزل سطر تاني · ellipsis (…) / تلت نقط لما الكلام يتقص.

## Lesson 109 — Two ears for one voice note: Jais for Arabic, Qwen for English (ودنين لنفس الفويس نوت: Jais للعربي و Qwen للإنجليزي)

1. **What we built and why.** Analogy: an office with two typists. One types English fast; the other was born in
   Cairo and catches Egyptian words the first one misses. The receptionist listens to the first sentence and hands the
   whole tape to the right typist. In the app: Qwen3-ASR hears the first piece of a voice note. If it is Arabic (or
   Arabic mixed with English), Jais-ASR writes that piece and every piece after it; English stays with Qwen. On the
   FLEURS Egyptian test (428 clips) Jais made fewer mistakes: WER 7.29 % vs 9.35 % (about 6.7 s per clip vs 4.3 s).
   Jais has its own small engine that starts only when an Arabic note needs it and stops after 2 idle minutes.
   Each note shows "Written by Jais-ASR · Egyptian Arabic"; Settings → Speech has "Always use Qwen".
2. **Key code** (`app/sidecar/transcribe/transcribe.py`):
   ```python
   def two_models(ask_qwen, ask_jais):
       chosen = {}                              # decided once per recording
       def ask(wav, language):
           if "model" not in chosen:
               first = ask_qwen(wav, language)  # the receptionist hears piece 1
               if not is_arabic(first):         # English → Qwen keeps it
                   chosen["model"] = "qwen"
                   return {**first, "model": "qwen"}
               chosen["model"] = "jais"         # Arabic or mixed → Jais from now on
           if chosen["model"] == "jais":
               return {**untag(ask_jais(wav, language)), "model": "jais"}  # "[EG]" tag off the text, kept as the label
           return {**ask_qwen(wav, language), "model": "qwen"}
       return ask
   ```
3. **Safety:** the audio never leaves the laptop (both engines are local). Jais uses about 7 GB, so it only runs when
   needed and stops when idle; if it is missing or fails to start, the note is still written by Qwen (never lost).
   The model files are checked by size and SHA-256 before use. The dialect tag is removed from the text by code, so
   Ali's note shows only what he said.
4. **How it looks:** `docs/img/js3_jais_card_light_1280.png`, `js3_jais_card_dark_1280.png`, `js3_jais_card_light_390.png`,
   `js3_note_light.png`, `js3_settings_light_1280.png` (+ dark).
5. **Practice task:** in `test_js3.py`, add a case where the first piece is "ok ok" and the rest is Arabic. Which model
   writes the note? Is that what you want? (Hint: the first piece decides.)
6. **Terms:** speech recognition (ASR) / تحويل الكلام لكتابة · dialect / لهجة · WER (word error rate) / نسبة الكلمات
   الغلط · idle / فاضي مش شغال · fallback / خطة بديلة.

## Lesson 110 — Handwriting that is read once, and not forgotten (الكتابة بخط إيدك تتقري مرة واحدة ومتتنسيش)

**1. What we built and why.** *Analogy:* a secretary types your scribbled margin note on a sticky note and staples it to the scribble. If someone pulls out the staple every night, the next morning she sees an "untyped" scribble and types it again, so you get two sticky notes, then three. The fix: keep the staple.
*Real:* the typed "Handwritten" card remembers which ink it came from (`ink`), and the ink remembers it was already read (`read`). The PDF helper's safety check (`clean_note` / `clean_mark` in `app/sidecar/pdf/pdf_app.py`) only kept fields it knew, so both were thrown away when your work was kept. After closing and opening the PDF, the screen read the same handwriting again and added a second card, every time. Now the check keeps both, safely. A second fix: if the AI was busy answering a chat (or the engine was starting) at the moment you stopped writing, the note was only tried again when you drew something else. Now it tries again by itself after 5 s, 10 s, 20 s… (at most 6 times).

**2. The key code** (`pdf_app.py`):
```python
INK_READ = {"note", "not_writing", "cant_read"}        # the only three answers the screen ever saves
if isinstance(m.get("read"), str) and m["read"] in INK_READ:
    out["read"] = m["read"]                            # this ink was already read: never read it twice
if isinstance(n.get("ink"), str) and n["ink"]:
    out["ink"] = n["ink"][:40]                         # the staple: which ink this card came from
```
And `ink.ts`: `inkRetryMs("busy", 0)` → 5000 ms; `"no_model"`, `"cant_read"`, `"not_writing"` → `null` (no retry).

**3. Safety.** Only known values are kept (a strange `read` value is dropped, the mark itself stays; a link that isn't plain text is dropped). Nothing new leaves the laptop. "No Photos model" is never retried by itself, so the app doesn't keep trying to load a model that isn't there. Tests: a test that failed before the fix; a generator of 10,000 kept-work cases + a held-out 10,000 (0 wrong, 72 % different shapes) that the old code fails.

**4. How it looks.** No change on screen: you simply get one card per handwriting, after any number of closes and opens. What the app should show while reading / when it can't read is Ali's choice: `mockups/pdf_handwriting_options.html` (shots `docs/img/pdf_hw_options_hs2_*`).

**5. Practice task.** In `ink.ts`, `INK_TRIES = 6`. Add up the waits for "busy": 5 + 10 + 20 + 40 + 80 + 120 s. How long until the app stops trying by itself? (Answer: 275 s, about 4.6 minutes.)

**6. New terms.**
- round trip (save, then open again) / رايح جاي: تحفظ وترجع تفتح
- field (one named value in a record) / خانة
- retry with back-off (wait longer each time) / تعيد المحاولة وتستنى أكتر كل مرة
- allow-list (only known values pass) / قايمة المسموح بس

## Lesson 111 — Skills like Claude, and answers that fold their steps (مهارات زي Claude، وإجابات بتطوي خطواتها)

1. **What we built and why.** Analogy: a kitchen with recipe cards in a drawer. The cook reads only the card titles
   until a dish needs one, then pulls out that card. A skill is such a card: a folder with `SKILL.md` (name, one-line
   description, then the steps), in the same format Claude uses, so the same card works in both. The AI now sees only
   the names and descriptions; when a skill fits, it opens it with the `read_skill` tool. The Skills screen shows the
   cards in groups (Work · Papers · Learning · Other) with on/off switches, a page per skill (About · Used in · File),
   and one "+ Add skill" menu. Under an answer: the skill chip and "Not this skill". Ali also asked (2026-12-10)
   "fold every answer like claude": when any answer is done, its steps fold into one "✓ N steps" line.
2. **Key code** (`src/toolsText.ts`, the one place that decides what stays in sight):
   ```ts
   export const keepsInSight = (n: ToolNote) =>
     !n.ok                                              // something went wrong: never hidden
     || (n.tool === "make_file" && !!n.file?.path)       // a made file card (open it)
     || (n.tool === "maths" && !!n.maths)                // the maths card (checked answer)
     || (n.tool === "own_file" && !!n.own)               // a copy of Ali's own file
     || n.tool === "excel_folder" || !!n.code             // Excel places with Open; code and its output
     || canUndo(n);                                      // an Undo button
   ```
   Everything else (plain step lines) goes inside `<details>` with the summary "✓ N steps".
3. **Safety:** a skill's program never runs by itself: Ali is asked first and it runs only in the code box. A made-up
   or switched-off skill name, or a path outside the skill's folder, is refused by code. Removing a skill moves it to a
   trash, never deletes it. Folding never hides a mistake, a file, a checked number or a button Ali must press: the
   first try hid them and 6 screen checks failed, so the rule above was added and all 10 checks pass again.
4. **How it looks:** `docs/img/skills_list_light_1280.png`, `skills_page_*`, `skills_chip_*`, `skills_steps_*` (+ dark, 390).
5. **Practice task:** in `tests/stepsFold.test.ts`, add a case: a `calc` step that worked. Should it fold? Run
   `npx vitest run tests/stepsFold.test.ts` to see if you were right.
6. **Terms:** skill / مهارة (كارت وصفة) · progressive disclosure / بنوري الحاجة بس لما تلزم · fold / نطوي ·
   in sight / قدام عينك · trash / سلة المهملات.

## Lesson 112 — the support board that knows when it may answer alone

(Support helper, SU-U1–U5.)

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

## Lesson 113 — sending money numbers to another app safely

(Attune link, AT-U1–U6.)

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

## Lesson 114 — Try Windows before Windows tries you

(Helper Tasks 25–32.)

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

## Lesson 115 — Test the model on your own kind of pictures

(Helper Tasks 25–32.)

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

## Lesson 116 — A door that only opens inward

(Helper Tasks 25–32.)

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

## Lesson 117 — A test whose answers are built backwards

(Helper Tasks 25–32.)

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

## Lesson 118 — Try the ways in order, keep the first that fits

(Helper Tasks 25–32.)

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

## Lesson 119 — A calculator that never guesses

(Helper Tasks 25–32.)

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

## Lesson 120 — The teller who must call the manager: support mail that always goes to Ali (إيميلات الدعم اللي لازم تروح لعلي)

*From the helper (helper Task 36); copied from `docs/HELPER_NOTES.md` and numbered at the merge, 2026-12-10.*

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

## Lesson 121 — A driving examiner with a checklist: the Attune auto-tester (فاحص بيمشي على ليستة)

*From the helper (helper Task 34); copied from `docs/HELPER_NOTES.md` and numbered at the merge, 2026-12-10.*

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

## Lesson 122 — The small tag under your handwriting (التاج الصغير تحت خط إيدك)

*From the helper (HS2 + HS5); copied from `docs/HELPER_NOTES.md` and numbered at the merge, 2026-12-10.*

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

## Lesson 123 — One bad file name must not lose the whole chat (اسم ملف واحد غلط مايضيّعش الشات كله)

**1. What we built and why.** *Analogy:* a post office that refuses a whole sack of letters because one envelope has a
smudged address. Better: rewrite that one address neatly, keep a note of the old one, and deliver everything.
*Real:* a WhatsApp export (zip) can hold a file whose name Windows refuses: `Quote? v2.pdf`, `a|b.jpg`, `report.`
(ends in a dot), `aux.opus` (AUX is a reserved device name on Windows). The app unpacked names exactly as they were, so
on Windows `open()` failed and **the whole export would not open**: Ali got no chat at all. The helper found it (Task 32)
and wrote a test that failed on purpose. Now every piece of every name is cleaned with the same rule the phone uses, and
the chat text's file names are cleaned the same way, so a voice note is still matched to its message.
The generator found a **second real bug**: any name with a `:` in its first part (e.g. `Quote 10:30.pdf`) was silently
skipped, because the guard against drive paths (`C:\...`) was too wide. Now only a real drive letter is skipped.

**2. The key code** (`app/sidecar/transcribe/chat_export.py`):
```python
def safe_part(part):
    n = "".join(c for c in part if ord(c) >= 32 and c not in '\\/:*?"<>|')  # drop what Windows refuses
    n = n.strip(" .")                                  # Windows drops dots/spaces at the end: do it ourselves
    if not n: return "_"                               # a name made only of bad letters still gets a name
    stem = n.split(".")[0].strip().upper()
    return "_" + n if stem in _WIN_RESERVED else n     # "aux.opus" -> "_aux.opus" (in front, like the phone)
def is_drive(first):                                   # only "C:" style is a drive; "Quote 10:30.pdf" is not
    return len(first) >= 2 and first[1] == ":" and first[0].isascii() and first[0].isalpha()
```
Two names that clean to the same name (`a?.pdf` and `a.pdf`) both survive: the second becomes `a (2).pdf`.

**3. Safety.** Nothing leaves the export folder: `..`, `/abs` and drive paths are still skipped, and every file is still
checked to land inside the folder after cleaning. Sizes and file counts stay capped. No file is lost and none overwrites
another. Ali's own chat text is not changed: only the names on disk are cleaned.

**4. How it looks** (no screen change; what happens to the files):
```
zip:  "Quote? v2.pdf"  "aux.opus"   "report."  "Quote 10:30.pdf"  "C:/win.txt"
 ->   "Quote v2.pdf"   "_aux.opus"  "report"   "Quote 1030.pdf"   (skipped: a drive path)
chat: "Quote? v2.pdf (file attached)"  -> cleaned the same way -> found: "Quote v2.pdf" ✓
```

**5. Practice task.** In Python: `import chat_export as C; C.safe_part("COM1.txt")`. What comes out, and why? Then try
`C.safe_part("...")`. (Hint: a name with no letters left still needs a name.)

**6. New terms.**
- reserved name (a name Windows keeps for devices) / اسم محجوز لويندوز
- file name cleaning (sanitising) / تنضيف اسم الملف
- drive letter (C:, D:) / حرف الدرايف
- generator test / اختبار بيولّد حالات كتير لوحده
- collision (two names become one) / تصادم: اسمين بقوا اسم واحد

## Lesson 124 — Fold the work, never the result (اطوي الشغل، بس ماتطويش النتيجة)

**1. What we built and why.** *Analogy:* a mechanic gives you back your car with one folded paper: "✓ 6 steps done".
You can unfold it to read each step. But the bill and the "your brake pads are worn" note are stapled on top, not
folded inside. *Real:* every chat answer now folds its tool steps into one line "✓ N steps" once it is done (like
Claude; open while it works). What stays outside the fold: results (maths card, a made file, copies of your files,
Excel sources), anything with an Undo (remembered, forgot, saved assistant), anything that failed, and "↷ Answered
without the skill …" (the answer to your own "Not this skill" press). Ali chose "do what's best"; this keeps Claude's
tidiness without hiding a result one click away.

**2. The key code** (`app/desktop/src/skillsText.ts`, the one shared place):
```ts
export const stepShown = (n: ToolNote, done: boolean) =>
  done && (!n.ok                    // a failure is never hidden
    || hasCard(n) || canUndo(n)     // a made file; a change to your data with Undo
    || (n.tool === "maths" && !!n.maths) || (n.tool === "own_file" && !!n.own)
    || (n.tool === "excel_folder" && (n.excel?.sources.length ?? 0) > 0));
// foldSteps(): while working nothing is outside (the box is open); n counts only the folded ones
```

**3. Safety.** Nothing that changed your data or went wrong can be folded away, so you always see the Undo button
and every failure. The rule lives in one function the screen calls; a test runs 22,500 random answers through it and
fails a version that hides failures. Looking at the screenshots found my own first mistake: "Answered without the
skill" was folded away; fixed and tested.

**4. How it looks** (`docs/img/tools_maths_en_light.png`, `skills_steps_light_1280.png`):
```
▸ ✓ 3 steps                      ← web search, reading a file… (press to open)
┌ 🧮 x = 10 , x = 15 ✓ checked ┐ ← the result, always visible
└──────────────────────────────┘
```

**5. Practice task.** In `foldSteps`, an answer has 1 web search (ok) and 1 maths result. What is `n`? Is there a box?
Now make the web search fail: what changes? (Answer: n = 1 with a box; then n = 0, no box, both shown.)

**6. New terms.**
- fold / collapse (hide inside one line) / تطوي
- result card / كارت النتيجة
- undo / تراجع
- single source of truth (one place decides) / مكان واحد بيقرر

## Lesson 125 — The phone's front door: Share › Super App (باب الموبايل: Share › Super App)

**1. What we built and why.** *Analogy:* a reception desk. A courier (WhatsApp, Gallery, Files) drops parcels; the
receptionist doesn't open them or send them on by herself. She shows you the pile and asks once: "Which site, and
what should I do with the photos?" *Real:* the helper built the door (Task 26: Android hands items over, they are
copied into the app's own inbox). This adds the screen: when the app comes to the front it looks at the inbox and
shows "📥 Shared with Super App" with each item, its size, and the same question as the photo sheet Ali picked (S5:
site typed once, one choice per batch). PDFs and files need no question: one "Add". Too-big or unreadable items are
told and cleared, never added.

**2. The key code** (`app/desktop/src/mobile.ts`):
```ts
export function sharedPlan(l: MSharedList) {
  const ok = l.items.filter((x) => !x.problem);       // a broken item would make "take" refuse the whole batch
  const photos = ok.filter((x) => x.kind === "photo");
  return { take: ok.map((x) => x.id), photos: photos.length, files: ok.length - photos.length,
    bad: l.items.filter((x) => !!x.problem).map((x) => x.id),   // told on the card, then cleared
    needsSite: photos.length > 0, all: l.items.map((x) => x.id), more: Math.max(0, l.skipped) };
}
```

**3. Safety.** Nothing is added by itself: only your "Add". "Don't add" deletes only the app's own copies; your
originals in WhatsApp or the Gallery are never touched. The Rust side (Task 26) still checks every id and size again,
and only copies from `content://` items, so another app can't make us read our own private files.

**4. How it looks:** `docs/img/mobile_shared_light_390.png` (3 photos + a PDF + one too-big video, "Add 4").
Looking at the first screenshot found two mistakes the checks missed (sizes shown as "240000.0 MB", Add not gold);
both fixed, and the check now tests the sizes and the gold colour.

**5. Practice task.** Share 2 photos and 1 PDF where one photo is "too_big". What does the card say for "Photos: ·
Files:", and what does "Add" say? (Answer: Photos: 1 · Files: 1, "Add 2".)

**6. New terms.**
- share target (an app that shows in the Share menu) / تطبيق بيظهر في قايمة المشاركة
- inbox (the waiting folder) / صندوق الوارد
- batch (one group sent together) / دفعة واحدة

## Lesson 126 — Pick the shelf before the furniture arrives (اختار الرف قبل ما العفش يوصل)

**1. What we built and why.** *Analogy:* tell the movers which room to use before they unload 114 GB of furniture.
Once it is in, moving it again is slow and risky. *Real:* the wizard's models screen now says which drive the AI
models go on, with its free space and what is needed (models + 10 % room). "Change drive" lists the laptop's own
fixed drives (no USB sticks): a drive without room can't be picked. Picking one saves it in the app's folder and the
app restarts, then the wizard reopens on the same screen. Once any model has a byte on disk, the choice is closed.
And "Next: …" under the step bar says what is left (WZ3). Ali said "do what's best": these were the Recommended IN3 + WZ3.

**2. The key code** (`app/desktop/src-tauri/src/models_place.rs`):
```rust
pub fn choose(data: &Path, root: &str, need_mb: u64, roots: &[(PathBuf, Option<u64>)], has_bytes: bool) -> Result<PathBuf, &'static str> {
    if has_bytes { return Err("has_models"); }                    // never move models already there
    let (r, free) = roots.iter().find(|(r, _)| r.display().to_string() == root).ok_or("bad_drive")?; // only listed drives
    if !free.is_some_and(|f| f >= need_mb) { return Err("no_room"); }  // unknown free space is not "room"
    let dir = dir_on(r);                                          // <drive>\SuperApp\models, the app's own folder
    /* written to a .part file, then renamed: a crash never leaves half a setting */
}
```

**3. Safety.** Every rule is checked before anything is written; a refusal writes nothing (tested). A hand-edited
settings file pointing elsewhere (`/etc`, `..`) is not trusted at start. Downloads still check free space before each
byte. Your files are never moved: the folder is the app's own.

**4. How it looks:** `docs/img/wizard_3drives_light_1280.png`:
```
💾 The models go on C:\ (612 GB free, 109.5 GB needed with room)
C:\ · 612 GB free · now
D:\ · 900 GB free                [ Use D:\ (the app restarts) ]
E:\ · 40 GB free: not enough
```

**5. Practice task.** The models total 99.6 GB. Work out "needed with room" yourself (add 10 %) and check it matches
the screen. Why does a drive with "free space not known" not get a button? (Answer: 109.5 GB; we don't promise room
we can't see.)

**6. New terms.**
- fixed drive (inside the laptop, not USB) / درايف ثابت جوه اللابتوب
- free space / المساحة الفاضية
- restart (close and open again by itself) / يقفل ويفتح تاني لوحده
- atomic write (.part then rename) / كتابة يا كلها يا مفيش

## Lesson 127 — The AI talks, the calculator weighs (الـ AI بيتكلم، والآلة الحاسبة هي اللي بتوزن)

**1. What we built and why.** *Analogy:* at the weighbridge, the driver can say "about 50 tons", but the ticket is
printed by the scale. *Real:* the helper built `calc.py` (Task 28): exact unit conversions (t, kN, bar, psi, hp…),
Egypt working days (Friday + Saturday weekend, official holidays) and EGP money (VAT 14 %, to the piaster). Today it
became a tool the model can call: "calc", one short sentence in, the exact answer out. The answer shows in the chat
as "🧮 50 t = 490.3325 kN · ✓ checked" and is never folded away. If calc doesn't understand, it says so; it never
guesses. Also packed into the Windows app, with its tests run on that Python in every build.

**2. The key code** (`app/sidecar/calc/calc.py`, the door the app uses):
```python
def run(req):
    text = req.get("text")
    if not isinstance(text, str) or not text.strip() or len(text) > 2000:
        return {"ok": False, "refused": "bad_request"}      # nothing to weigh
    r = ask(text, today)                                      # the helper's exact code (Fraction / Decimal)
    if r.get("kind") == "unknown":
        return {"ok": False, "refused": "unknown"}           # never a guess
    return {"ok": True, "answer": r["answer"], "value": _plain(r["value"])}  # "196133/400", "12500.00": no float
```

**3. Safety.** No float anywhere (0.1 can't be stored exactly; money would drift by piasters). The helper runs with
`-I` (Python ignores anything planted in the user's folders) and one line at a time, stopped if it hangs (40 s).
A test checks that 2,500 generated questions give through the door exactly what calc gives directly.
While packing it, a pack test showed two libraries (fsrs, tzdata, for flashcards) had no Windows file in the lock:
added with PyPI's checksums, which match our kept copies byte for byte.

**4. How it looks:**
```
You: How many kN is a 50 t load?
▸ ✓ 1 step
🧮 50 t = 490.3325 kN · ✓ checked        ← the calculator's line, always visible
AI: About 490 kN (it uses standard gravity, 9.80665).
```

**5. Practice task.** Run `echo '{"text":"VAT on 12,500 EGP"}' | python -I app/sidecar/calc/calc.py` and check the gross
by hand: 12,500 × 1.14. Then try `{"text":"10 working days after 2026-12-09"}` and count the days on a calendar,
skipping Fridays and Saturdays. (Answers: 14,250.00 EGP; Wednesday 2026-12-23.)

**6. New terms.**
- tool call (the AI asks code to do a job) / الـ AI بيطلب من الكود يعمل حاجة
- exact (fraction / decimal, no rounding drift) / دقيق بالظبط
- lock file (exact versions + checksums) / ملف بيثبّت النسخ
- checksum (SHA-256, a file's fingerprint) / بصمة الملف

## Lesson 128 — Two words with the same name (كلمتين ليهم نفس الاسم)
1. **What and why.** Ali's PX13 screenshot (2026-12-10): the bottom bar said "Engine / ready" on two lines and was cut
   off at the window's edge. Everyday picture: two employees both called "Ahmed". You tell "Ahmed" to stretch across
   the whole desk, and *both* do it, so the small desk gets squeezed. In the code the bar's items had the class name
   `wide` (meaning "show only when there is room"), but the gold buttons already used `wide` to mean "full width". So
   each bar item tried to be 100 % wide, and they squeezed "Engine ready" onto two lines. The second cause: the page row
   was allowed to grow taller than the window (`1fr` grows with its content), which pushed the bar below the edge.
2. **Key code (styles.css):**
   ```css
   .win { grid-template-rows: minmax(0, 1fr) 30px; }  /* the top row never pushes the bar out */
   .side { min-height: 0; overflow-y: auto; }          /* a long sidebar scrolls instead */
   .status > * { white-space: nowrap; flex-shrink: 0; } /* every item on one line, at every width */
   .status .engine { min-width: 0; flex-shrink: 1; text-overflow: ellipsis; } /* only this may shorten with "…" */
   ```
   And in App.tsx the bar's items are now `sb-wide` (status-bar wide), a name nobody else uses.
3. **Safety.** No data is touched; this is only the layout. The risk was hiding the engine's state, which would hide a
   problem from Ali. Now the engine line is the one item that is always shown (shortened with "…" if needed).
4. **How it looks.** `docs/img/px13_main_fixed_dark.png`, `px13_main_fixed_light.png` (1143×714, the PX13's size);
   `status_bar_px13_dark/light.png`.
5. **Practice.** In DevTools (F12), add the class `wide` to any `<span>` in the bottom bar and watch it stretch. Then
   remove it. That is the bug in one click.
6. **Terms.** class name / اسم الكلاس · name clash / تعارض أسماء · grid row / صف الشبكة · overflow / المحتوى بيطلع
   برّه · ellipsis "…" / تلات نقط.
- **Test that keeps it fixed:** `scripts/shot_phone.cjs` now checks 8 window sizes (1920×1080 down to 390×800, including
  1143×714) in light and dark: every bar item on one line, nothing cut at the right, the bar inside the window. The old
  code fails it at 990×640 and 800×600; the new code passes.

## Lesson 129 — The suitcase and the hand luggage (الشنطة والهاند باج)
1. **What and why.** Ali's PX13 (2026-12-10): the Brain finished downloading, yet every chat said "No model fits in
   memory right now". Everyday picture: an airline lets you check in 64 kg. Your luggage weighs 78.7 kg, but 26.8 kg
   of it is hand luggage that goes in the cabin with you. The desk clerk weighed *everything* and refused you. The
   Brain is 78.7 GB on disk, but its big lookup table (26.8 GB) is kept in normal memory by the engine rule
   `per_layer_token_embd=CPU`, so only **51.9 GB** goes on the graphics memory (64 GB). The chooser counted the whole
   download, so it never let the Brain load.
2. **Key code (catalog.rs):**
   ```rust
   pub fn size_mb(&self) -> u64 { self.total_bytes().div_ceil(MIB) }          // the disk: the whole download
   pub fn gpu_mb(&self) -> u64 {                                               // the GPU: minus the hand luggage
       self.total_bytes().saturating_sub(self.cpu_bytes).div_ceil(MIB)
   }
   // cpu_bytes is refused unless an override-tensor "=CPU" rule really keeps those bytes off the GPU,
   // and it can never be all of the model
   models.iter().filter(|m| is_installed(m, dir)).map(|m| (m.id.clone(), m.gpu_mb()))   // what the chooser sees
   ```
   `cpu_bytes` was **measured**, not guessed: the app's helper script reads the file's tensor table from Hugging Face
   (only the first 4 MB): part 2 holds exactly one tensor, 28,800,138,240 bytes.
3. **Safety.** If `cpu_bytes` were too big, the chooser would say "fits" and the load would fail halfway. So it is
   refused without the engine rule, refused if it is the whole model, and the real loader still measures again
   (router.rs uses the engine's own number). Nothing about Ali's data changes.
4. **How it looks.** Before: "No model fits in memory right now. Open Models to unload one." After: the chooser lets the
   Brain load (to be confirmed on the PX13 with the next build: the bar should show about 52 GB of 64 GB).
5. **Practice.** In `team_p.json` the second-choice model `qwen4` has `cpu_bytes` 11,520,258,048. Its download is
   33,512,032,704 bytes. Work out its GPU size in GB (÷ 1024³), then check your answer: 20.48 GB.
6. **Terms.** GPU memory / ذاكرة كارت الشاشة · normal memory (RAM) / الرامات العادية · tensor / تنسور (جدول أرقام جوه
   الموديل) · header / الراس (أول جزء في الملف) · planner / اللي بيخطط للذاكرة.
- **Tests:** `app/engine/tests/gpu_size.rs`: the real list (Brain 53,144 MB on the GPU), Ali's exact case (64 GB,
  Brain + search downloaded → the Brain answers; the old count refused it), parse rules, and a generator with 10,000 +
  10,000 held-out cases (0 wrong, 5 shapes). The broken version (counting the whole download) fails 3 tests.

## Lesson 130 — Knock quietly (اخبط بالراحة)
1. **What and why.** Ali's PX13 (2026-12-10): an empty black window titled "C:\Users\alydi\Super App\pyt…" popped up
   while the app worked. Everyday picture: a helper who slams the door every time he goes to the storeroom. The work is
   fine, but everyone jumps. On Windows, starting a small program (Python, PowerShell) opens a black **console window**
   unless you ask for "no window". Four places in the app forgot to ask.
2. **Key code (code_tool.rs, used by every place that starts a program):**
   ```rust
   pub fn quiet(c: &mut std::process::Command) {
       #[cfg(windows)]                                  // only on Windows: other systems have no such window
       {
           use std::os::windows::process::CommandExt;
           c.creation_flags(0x0800_0000);               // CREATE_NO_WINDOW: start it with no black window
       }
   }
   // py_cmd(), PowerShell and msiexec now all call quiet(&mut cmd) before they start
   ```
3. **Safety.** Hiding the window hides nothing from Ali: the program's output still comes back to the app and is shown
   in the chat steps; only the empty console goes. Opening Explorer on purpose (Show in folder) is the one allowed
   exception, listed by name in the test.
4. **How it looks.** Before: a black box flashes up over the app. After: nothing appears; the answer just arrives.
5. **Practice.** Open `app/desktop/src-tauri/tests/no_black_windows.rs` and find the list of allowed exceptions. Why is
   `explorer.exe` allowed to open a window?
6. **Terms.** console window / شباك الأوامر الأسود · process / برنامج شغال · flag / علامة (إعداد صغير) · exception / استثناء.
- **Tests:** `no_black_windows.rs` reads every `Command::new(` in the desktop, engine, codebox and phone-link code and
  fails if one has no `quiet(`/`creation_flags(` nearby. The old code fails at 4 places; the new code passes.

## Lesson 131 — Show your working (وريني الحل)
1. **What and why.** Ali asked "1280*288/18". Two mistakes showed up: (a) the maths tool got the sum as a *list* of one
   expression and turned it into an equation "x − 20480 = 0"; (b) the number checker flagged **16** as made up, though
   the answer had written "1280 × 288 = 368,640, ÷ 18 = 20,480 … 288 ÷ 18 = 16". Everyday picture: a teacher who marks a
   number wrong without looking at the working written right next to it. Now (a) a list with exactly one item is read
   as that one item, and (b) the checker accepts a number when the answer itself shows the sum that makes it, from
   numbers that are already known.
2. **Key code:**
   ```python
   # solver.py: "evaluate" with exprs=["1280*288/18"] → the one item is the expression
   if op != "solve" and not str(req.get("expr") or "").strip() and isinstance(ex, list):
       items = [x for x in ex if isinstance(x, str) and x.strip()]
       if len(items) != 1: raise Refused("one_expr", ...)   # two or more: refuse, never guess
       req = {**req, "expr": items[0]}
   ```
   ```rust
   // tool_box.rs: "288 ÷ 18 = 16" → 16 is confirmed only if 288 and 18 are already known
   //  and 288/18 really is 16 (to the decimals written: 55.00 must be exact to 2 places)
   let confirmed = worked_out(answer, &unknown);
   ```
3. **Safety.** The checker is still strict: "1 + 2 × 3 = 6" is *not* accepted (the sum is really 7), a sum from an
   unknown number is not accepted, and "55.00" must be right to two decimals. So a made-up number cannot sneak in by
   writing a fake sum next to it.
4. **How it looks.** Before: "The maths tool couldn't read: evaluate" + "x − 20480 = 0" + "⚠ 16 isn't in the tools'
   results". After: **20,480**, one maths card, no warning.
5. **Practice.** Would the checker accept "43,820 ÷ 804 = 55.00"? Work out 43,820 ÷ 804 to 2 decimals first. (No: it is 54.50.)
6. **Terms.** expression / تعبير رياضي · equation / معادلة · working / خطوات الحل · tolerance / السماحية (أد إيه مسموح الفرق).
- **Tests:** `test_solver.py::test_list_of_one` (2,500 cases; the old code fails) and `tests/worked_out.rs` (Ali's
  example, the strict examples above, 10,000 + held-out + a fresh held-out: 0 wrong). The held-out run found a real
  bug (decimals were read from the cleaned number, so "55.00" counted as "55"); fixed.

## Lesson 132 — Print it, don't show the typesetting codes (اطبعها، متورّيش أكواد الطباعة)
1. **What and why.** Ali (2026-12-10): "look how it writes, i want it like claude". The model writes its answer in
   **Markdown**: `**bold**`, `## heading`, `| table |`. The app showed those marks as they are. Everyday picture: you
   ask for a printed letter and get the typesetter's codes. Now `markdown.tsx` reads the marks and draws real headings,
   bold, lists, tables and code boxes, like Claude.
2. **Key code (markdown.tsx):**
   ```tsx
   export function Markdown({ text, caret, className }) {
     const bs = blocks(text);                        // 1. split into blocks: heading, list, table, code, paragraph…
     return <div className={"md " + (className ?? "")}>
       {bs.map((b, i) => draw(b, i))}                 // 2. each block becomes a real React element
     </div>;                                          //    never innerHTML: text stays text
   }
   // links are shown as text with the address on hover, never clickable (nothing is opened by itself)
   ```
3. **Safety.** The answer is turned into elements one by one, never pasted in as HTML, so a model (or a web page it
   read) that writes `<script>` or `<img onerror=…>` shows those letters, and nothing runs. Links are never live.
   Half-written marks while the answer streams ("**bol") stay plain until they are closed.
4. **How it looks.** `docs/img/markdown_light.png`, `markdown_dark.png`, `markdown_light_390.png`,
   `markdown_dark_390.png`: a heading, a bordered table with the number column on the right, a numbered list, bullets.
5. **Practice.** In the preview, ask "Explain gold karats". Find in `src/chat.ts` the text that makes the table, and add
   a row for 14 karat (14 ÷ 24 = 58.3 %).
6. **Terms.** Markdown / ماركداون (علامات تنسيق بسيطة) · render / يرسم · element / عنصر في الصفحة · streaming / الرد بيتكتب حتة حتة.
- **Tests:** `tests/markdown.test.ts` (Ali's gold example: 6 bold, 1 table, 6 rows, no `**` left; maths stays maths;
  safety; 2,500 cases every run; with MD_FULL=1: 10,000 + 10,000 HARD + 10,000 held-out + 10,000 fresh held-out, all
  0 wrong; shapes 42 %, below the 60 % aim). Real bugs found: direction marks before ``` and tables. Screenshot check
  `scripts/shot_markdown.cjs` found "Kara / t" splitting on the phone; fixed.

## Lesson 133 — The window stays, the paper moves (الشباك ثابت، والورقة هي اللي بتتحرك)
1. **What and why.** Ali (2026-12-10): "i want the scrolling to be like claude, the sidebar and the things doesn't go
   down while i scroll". In his build the *whole window* scrolled: with a long chat the sidebar moved up 1,559 px and
   the box you type in slid away. Everyday picture: reading a long receipt through a shop window; the window frame
   should stay still and only the paper should slide. The fix: the window's main row is told it may be **smaller**
   than its content (`minmax(0, 1fr)`), so the chat area keeps its own scroll bar instead of stretching the page.
2. **Key code (styles.css):**
   ```css
   .win  { grid-template-rows: minmax(0, 1fr) 30px; }  /* the main row never grows past the window */
   .side { min-height: 0; overflow-y: auto; }          /* a long sidebar scrolls by itself */
   .main { min-height: 0; }                            /* lets only the chat (.page) scroll */
   ```
3. **Safety.** Nothing is hidden or cut: every message is still reachable by scrolling the chat, and the sidebar
   scrolls on its own if it is longer than the window.
4. **How it looks.** `docs/img/scroll_top_light.png` / `scroll_top_dark.png`: scrolled to the top of a long chat, the
   sidebar, the composer and the status bar are where they always are.
5. **Practice.** In the browser's developer tools, change `minmax(0, 1fr)` back to `1fr` on `.win` and scroll a long
   chat. What moves now?
6. **Terms.** scroll / تمرير · grid / شبكة تقسيم الصفحة · row / صف · overflow / الزيادة اللي مش داخلة في المكان.
- **Tests:** `scripts/shot_scroll.cjs` at 1280×800, 1440×900, 990×640 and 390×800, light and dark: the window never
  scrolls, the sidebar, composer and status bar don't move, the messages do. The old styles fail it.

## Lesson 134 — A chapter title isn't a promise (عنوان الفصل مش وعد)
1. **What and why.** Ali's gold answer (2026-12-10) showed "⚠ “**The context [3]**”: [3] doesn't say this". The
   checker reads every line that cites a page and checks that the page really says it. But "The context" is a
   **heading**, a label for what comes next, not a fact. Everyday picture: a teacher marking the title "Chapter 3:
   The Nile" as a false claim because page 3 never says "Chapter". Now a short heading line (starts with `#`, or is all
   bold, at most 6 words, no numbers) is skipped; every real sentence under it is still checked.
2. **Key code (trust.rs):**
   ```rust
   for s in sentences(answer) {
       let cited = cites(&s);
       if cited.is_empty() || is_label(&s) { continue; }   // a heading is not a claim
       ...                                                  // everything else: numbers + words checked as before
   }
   // is_label: "## …" or "**…**" (or "**…:**"), ≤ 6 words, no digits, no second bold run inside
   ```
3. **Safety.** A model could try to hide a made-up fact by writing it in bold. That doesn't work: a bold line with a
   number ("**4,999 EGP [3]**"), a long bold line, or a sentence with bold words inside is still checked, and the test
   proves a wrong bold number is still caught.
4. **How it looks.** Before: the warning line under Ali's gold answer. After: no warning for the heading; the answer
   shows its heading as a heading (Lesson 132).
5. **Practice.** Is "**Gold rose 2% [3]**" a label or a claim? (A claim: it has a number.)
6. **Terms.** heading / عنوان · claim / ادعاء (معلومة لازم تتأكد) · citation / إشارة للمصدر [3] · false alarm / إنذار كداب.
- **Tests:** `app/engine/tests/cite_labels.rs`: Ali's exact case, label and claim examples, a generator (5 heading
  styles × 4 bodies × bold/plain; 10,000 + 10,000 HARD + held-out + fresh held-out: 0 wrong, 40/40 shapes). The old
  code fails 2 tests. Generator bug said openly: `Rng::range` includes its top end; fixed in the generator.

## Lesson 135 — Signing in to Gmail without giving the app your password (تدخل على Gmail من غير ما تدّي البرنامج الباسورد)

1. **What we built and why.** Analogy: a hotel key card. You show your ID at the front desk (Google's own page), and
   the desk gives the app a card that opens only one door ("read email"), not your whole house. The app never sees
   your password. Google needs to know the app first, so a one-time guide in Settings → Connections → Gmail walks Ali
   through 6 steps in his Google Cloud (project, Gmail API, sign-in screen, publish, Desktop key, paste the Client ID
   and secret), with a drawing of each Google page and the button circled. Then **Connect** opens Google's sign-in in
   the browser; Google sends the answer back to the app on `127.0.0.1` (this computer only).
2. **Key code** (`src-tauri/src/google.rs`, the exact parts; tested):
   ```rust
   let p = pkce(&random32()?);                         // secret word kept here, its fingerprint sent to Google
   open(&auth_url(&id, &redirect, &["gmail.readonly"], &p.challenge, &state))?; // asks reading only
   match parse_back(&request_line, &state) {           // only the answer to OUR question (same `state`)
       Back::Code(c) => …,                             // swap it, proving it's us with p.verifier
       Back::Refused(e) => return Err(…),              // Ali pressed Cancel: nothing kept
       Back::NotOurs => continue,                      // another page or someone else's answer: ignored
   }
   let k = parse_keys(&answer, &asked)?;               // Google must give EXACTLY what was asked — more = refused
   secrets.set("SuperApp/google/gmail", &refresh)?;    // the long key → Windows Credential Manager
   ```
3. **Safety:** the password is typed only on Google's page; the app asks reading only (sending is a separate switch
   that asks Google again, and every email still asks Ali); the keys live in Windows Credential Manager, never in a
   file; the app opens only the 6 guide pages and Google's sign-in (anything else is refused); an email being sent
   can't grow extra lines (a hidden "Bcc:" in the subject is removed); Disconnect deletes the key.
4. **How it looks:** `docs/img/gmail_guide_step1_*.png`, `gmail_guide_step6_*.png`, `gmail_connected_*.png` (light, dark, 1280, 390).
5. **Practice task:** in `tests/google.rs`, `back_broken_rules_are_caught` turns off one rule at a time. Add a third
   broken rule: "accept an answer with no state at all". Run `cargo test --test google` and watch the generator catch it.
6. **Terms:** OAuth / تسجيل الدخول بتصريح محدود · scope (permission) / صلاحية · loopback 127.0.0.1 / الجهاز نفسه ·
   PKCE / كلمة سر مؤقتة تثبت إن ده نفس البرنامج · refresh token / المفتاح الطويل · Credential Manager / خزنة ويندوز.

## Lesson 136 — The phone says where it goes, and money waits for your finger (الموبايل بيقول الحاجة رايحة فين، والفلوس مستنية صباعك)

1. **What we built and why.** Analogy: a courier who asks "where should I drop this?" at the door instead of leaving
   everything in the hall, and a bank that asks for your fingerprint before money leaves. **SH2:** when Ali shares a
   file to the Super App on the phone, the sheet asks where it goes — Open in PDF, Library, Transcriber, Ask about it
   or Just save — only the places that fit that kind of file, the last choice first. The laptop does it when the file
   arrives. **PQ2:** the Attune money cards (budgets, receipts) also show on the phone: a notification says only
   "Attune: 4 money items waiting" (no amounts on the lock screen); tapping opens the card with its sums; Send asks the
   phone's own unlock (fingerprint or PIN).
2. **Key code** (one rule, two copies checked against each other: `phone_inbox.rs` and `mobile.ts`):
   ```rust
   pub fn file_dests(name: &str) -> &'static [&'static str] {
       match file_kind(name) {                     // by the name's ending
           "pdf" => &["pdf", "library", "ask", "save"],
           "audio" => &["transcriber", "ask", "save"],
           "doc" => &["library", "ask", "save"],
           _ => &["ask", "save"],
       }
   }
   pub fn file_dest(name: &str, asked: &str) -> &'static str {
       file_dests(name).iter().find(|d| **d == asked).copied().unwrap_or("save") // never refused: just saved
   }
   ```
   ```ts
   if (yes && isMoney(card) && !(await phoneUnlock(reason))) return; // no finger, no send
   ```
3. **Safety:** a place that doesn't fit (Transcriber for a zip) just saves the file; the file is always kept byte for
   byte; the laptop decides and checks the sums again before anything goes to Attune; the receipt photo's place on the
   laptop never goes to the phone; a card that doesn't add up can't be sent from the phone; one notification per new
   card, never an amount on it.
4. **How it looks:** `docs/img/mobile_shared_*.png` (the "Where do the files go?" row), `attune_phone_receipt_*.png`,
   `attune_phone_budget_*.png` (light, dark, 390, 1280).
5. **Practice task:** add ".heic" (iPhone photos) to the "doc" list in `phone_inbox.rs` only, then run
   `cargo test --test phone_file_dest` and `npx vitest run tests/fileDests.test.ts`. Which test tells you the two
   copies no longer agree? Put it back.
6. **Terms:** destination / المكان اللي رايحله · notification / إشعار · biometric unlock / فتح ببصمة الصباع ·
   lock screen / شاشة القفل · generator / مولّد حالات عشوائية.

## Lesson 137 — 3.5 means three and a half, exactly (٣٫٥ يعني تلاتة ونص بالظبط)
1. **What and why.** Ali's PX13 (2026-12-10): "whats 777 times 276 divided by 3.5" showed
   "61272.0000000000 , ≈ 61272.0000000000 · Approximate", and "I understood" showed the result, not the question.
   Everyday picture: a cashier who rounds 3.50 EGP to "about 3.4999999" and then tells you the bill is "roughly" right.
   A computer decimal (a *float*) is a close guess, not the exact number. Now every decimal Ali types is read as the exact
   fraction it is (3.5 = 7/2), so 777 × 276 ÷ 3.5 is **exactly 61,272**; "I understood" shows his sum as he typed it; and
   a result that ends comes back as a decimal (0.1 + 0.2 = 0.3, not 3/10). In the screen the number is grouped: 61,272.
   The same test found a second real bug: an exact fraction was "simplified" by `nsimplify` into a string of roots.
2. **Key code (solver.py):**
   ```python
   transformations=standard_transformations + (..., rationalize)   # "3.5" is read as 7/2, never 3.4999…
   v = f        # an exact fraction stays as it is (nsimplify turned 498380/9333 into roots)
   typed = ... tidy(req["expr"]) ...       # "I understood" = Ali's own sum, only × ÷ and spaces tidied
   shown = _decimal(exact) or show(exact)  # 25/4 → "6.25" when Ali typed decimals; 1/3 stays 1/3
   ```
3. **Safety.** Money and measurements must be exact: a float can be off in the 15th digit and then show "≈" on a sum
   that is exact. Python's own `Fraction` (not SymPy) is the test's oracle, so the checker and the checked can't share a
   mistake. Nothing else changes: unknown letters, dangerous words and too-big powers are still refused first.
4. **How it looks.** Before: "61272.0000000000 , ≈ 61272.0000000000 / Approximate: shown as a decimal ≈". After:
   "I understood: 777 × 276 ÷ 3.5" / **61,272** / "Exact · ✓ checked".
5. **Practice.** Ask the maths tool "12.5 * 8 / 0.25". Work it out first by hand. (400.)
6. **Terms.** float / رقم عشري تقريبي في الكمبيوتر · fraction / كسر · exact / مظبوط بالظبط · terminating decimal /
   كسر عشري بيخلص (زي 6.25) · oracle / الحَكَم اللي بنقارن بيه.
- **Also in this change — the typing box like Claude:** the messages scrolled *under* the search bar and the typing box
  and showed through (the strip behind them had no background). Now `.composewrap` is a near-solid strip across the whole
  chat width with a 14 px fade at its top, and it reaches the bottom edge. `shot_scroll.cjs` checks that no message shows
  through at 3 points and that the strip reaches the bottom (it caught an 8 px gap on the phone, fixed).
- **Tests:** `test_solver.py::test_decimals` (2,500 every run; 10,000 + 10,000 held-out + 10,000 fresh: 0 wrong; the
  old code fails 2,500 of 2,500), `tests/mathsText.test.ts` (61,272; grouping never after the point or inside algebra).

## Lesson 138 — A kitchen drawn by the AI, measured by code (مطبخ بيرسمه الذكاء الاصطناعي وبيقيسه الكود)

**1. What we built and why.** Think of a carpenter's apprentice and a tape measure. The apprentice (the AI) hears
"L-shaped kitchen 3.2 × 2.4 m with an island" and proposes where the units go. The tape measure (our code) checks every
millimetre before you see it: does each wall really fit? Do two units bump into each other in the corner? If not, the
exact problem goes back to the apprentice ("past the wall end by 5 mm") and it tries again, up to 3 times.
Then the code, not the AI, turns each unit into the boards to cut (sides, base, shelves, doors, back), packs them onto
2440 × 1220 sheets with the saw's width between them, never turning wood grain, and counts hinges, runners and legs.
Real screen: Design in the sidebar → the plan from above beside a 3D view you can turn → Units / Materials / Cutting
list / Sheets tabs → Export (Excel CSV).

**2. The key code** — the corner rule (`src/studio/layout.ts`), fixed this session after the test found a real clash:
```ts
export function cornerOf(d: Design, floor: boolean, depth = 560): number {
  // every wall-A unit of the same level that starts within this unit's depth of the corner
  const into = d.placed.filter((p) => p.wall === "A" && atLevel(p.unit, floor) && p.at < depth);
  return into.length ? Math.max(...into.map((p) => p.unit.d)) : 0; // start past the deepest one
}
const startOnB = (d: Design, u: Unit) =>      // a tall unit stands at both levels, so it checks both
  Math.max(atLevel(u, true) ? cornerOf(d, true, u.d) : 0, atLevel(u, false) ? cornerOf(d, false, u.d) : 0);
```
- Two units in the corner touch only when **each** reaches into the other's depth; before, only the unit standing
  exactly at 0 was checked, so a tall unit at 300 mm went through a sink on the other wall (seed 38 of the test).

**3. Safety.** The AI never decides a number you will cut: its answer is a small JSON plan that code checks
(`fromAi`), and anything wrong is refused with the reason. Designs are saved only in the app's own folder under a safe
id; an export goes only to Documents/Super App/Design, only as csv/svg/json/txt, never over an existing file. A test of
20,000 tricky names (`../`, Windows names like CON, invisible direction marks, Arabic, emoji) found that "../...CSV"
lost its ".csv" after cleaning; now the allowed type is always kept. Nothing is sent anywhere: the layout comes from the
laptop's own model.

**4. How it looks.** `docs/img/studio_light_1280.png` (plan + 3D), `studio_cut_light_390.png` (cutting list on a phone
width), `studio_sheet_dark_1280.png` (a sheet drawn), and a first photo-like render made by the new code:
`docs/img/studio_render_walnut.jpg`.
```
 say it ─▶ AI plan (JSON) ─▶ code checks every mm ─┬─ ok ─▶ plan + 3D + boards + sheets + hardware
                ▲                                  └─ problem ("past the wall end by 5 mm") ─┘ (max 3 tries)
```

**5. Practice.** In the studio, set wall A to 3195 mm. Which unit gets the warning, and by how many millimetres? Then
drag one 600 base unit to wall B and check the free-wall line again.

**6. New terms.**
- layout / توزيع (الوحدات على الحيطة)
- cutting list / قايمة التقطيع
- kerf (saw width) / عرض سلاح المنشار
- grain / اتجاه عروق الخشب
- oracle (an independent checker in a test) / مرجع مستقل بيتأكد من الإجابة
- path tracing / تتبّع مسار الضوء (رسم صورة كأنها متصوّرة)

## Lesson 139 — Real materials, your own library, and a picture made of light (خامات حقيقية، مكتبتك إنت، وصورة معمولة من الضوء)

**1. What we built and why.** A furniture showroom has a wall of sample boards: you touch the oak, put it next to the
marble, and imagine the kitchen. The studio now does the same. The Materials tab shows each board as a real-looking
tile (grain, veins, matt or gloss), a sample board puts the door, worktop and floor side by side, and you can say
"walnut doors and white marble" and the AI picks the tiles for you to check. Your own boards join the library with
"＋ Add material": a photo of the sample, its thickness and the sheet it comes in, so the cutting list stays exact for
the board you really buy. Then the Render tab takes the same kitchen and traces light through it like a camera
(path tracing): Quick for a look, Best for the cleanest picture (2,000 passes, 10 bounces, twice the screen size), from
the corner, facing the sink wall, or from the island, and Compare shows 2–4 door choices side by side.

**2. The key code** — what may join your library is decided by code (`src/studio/units.ts`):
```ts
export function materialProblems(m: Partial<Material>): string[] {
  const p: string[] = [];
  if (typeof m.id !== "string" || !/^own-[a-z0-9-]{1,40}$/.test(m.id)) p.push("id"); // a safe file-name id
  if (!Number.isInteger(m.t) || m.t! < 3 || m.t! > 50) p.push("thickness_3_50");     // real board thicknesses
  if (m.W! > m.L!) p.push("sheet_600_4200_by_300_2100");                             // (and the sizes in range)
  if (m.photo !== undefined && !/^data:image\/(jpeg|png|webp);base64,/.test(m.photo)) p.push("photo");
  return p; // empty = it may join; otherwise each word says what to fix
}
export const sheetOf = (id: string) => { const m = material(id); return { L: m.L ?? 2440, W: m.W ?? 1220 }; };
```
- `sheetOf` is the one place that says which sheet a material is cut from; the packing (`nest`) asks it for every
  material, so a 2800 × 2070 board of yours is packed on 2800 × 2070 sheets.

**3. Safety.** Only what you add joins the library, and the code checks every field first; the AI can only pick ids
that are already in the library for that use (anything invented is dropped, tested). Your photos are shrunk to 512 px
and kept on the laptop (studio/materials.json, at most 200 materials and 8 MB). Deleting one of yours asks first, and
is refused while the design still uses it. A saved render must really be a PNG (its first bytes are checked) and never
replaces a file. Rendering uses the laptop's own graphics; nothing is sent anywhere.

**4. How it looks.** `docs/img/studio_materials_light_1280.png` (tiles, sample board, your own tile marked "yours"),
`docs/img/studio_render_light_1280.png` (camera, Quick/Best, the picture), `docs/img/studio_compare_light_1280.png`.
```
 tiles ─┬─ click ───────────────▶ unit's front / board / worktop ─┐
        ├─ say it ─▶ AI picks ─▶ only library ids ─▶ Use these ───┤─▶ 3D (real look) ─▶ Render ─▶ PNG
        └─ ＋ Add ─▶ checked ─▶ your library (thickness, sheet) ──┘        └─▶ cutting list (exact)
```

**5. Practice.** Add your own board: "Beech 25 mm", sheet 3050 × 1300. Put it on the carcass, open the Cutting list
and check that the sheets column counts 3050 × 1300 sheets. Then try thickness 60 and read what the form says.

**6. New terms.**
- texture / ملمس (صورة الخامة على السطح)
- path tracing / تتبّع مسار الضوء
- sample (render pass) / تمريرة (مرة الضوء بيتحسب فيها)
- bounce / ارتداد الضوء
- camera angle / زاوية الكاميرا
- library / مكتبة الخامات

## Lesson 140 — A language teacher that never marks a right answer wrong (مدرّس لغة عمره ما يقول على الإجابة الصح غلط)

**1. What we built and why.** Think of a good language teacher with a stack of flashcards. Every lesson brings five new
words, says them aloud, shows them in a sentence, then quizzes you four ways: pick the meaning, put the words in order,
type it, match the pairs. Afterwards the words go into your card box, and the box decides which cards you see again
and when (FSRS: a new card comes back after 1 min if you press Again, 5½ min Hard, 10 min Good, 8 days Easy). The AI
plays the teacher who *writes* lessons and cards; code plays the examiner who checks every exercise has exactly one
right answer, grades your answers, and keeps the dates and the streak. Learn is in the sidebar; when cards are due,
the main screen shows "Turkish: 17 cards today (5 new + 12 review) · Start".

**2. The key code** — grading in `app/sidecar/learn/learn_app.py`, fixed this session after the test found a bug:
```python
def key(s):    # how answers are compared: spaces, invisible marks, case — and Turkish İ is plain i
    return C.same_text(s.replace("İ", "i"))      # Python lowercases "İ" to "i" + a hidden dot!
def plain(s):  # typed on a keyboard without Turkish letters: ş→s, ı→i, ğ→g, ç→c, ö→o, ü→u
    return unicodedata.normalize("NFC", key(s).translate(TR_PLAIN)).strip(" .,!?;:")
def grade(e, given):
    if any(key(given) == key(a) for a in answers): return "right"
    if any(plain(given) == plain(a) for a in answers): return "almost"   # right, letters shown
    return "wrong"
```
- Without `key`, typing "iki vinç var" for "İki vinç var." was marked wrong. The test of 10,000 answers found it.

**3. Safety.** The model never decides if you were right: code does, and a lesson with two right options, tokens that
don't make the sentence, or a pair with the wrong meaning is refused and sent back with the exact problem (3 tries).
Cards and lessons stay on the laptop (learn/cards.db). A photo of a sign is read by the OCR pack on the laptop and the
photo is deleted right after; nothing is sent anywhere. The same card twice is refused.

**4. How it looks.** `docs/img/learn_path_light_1280.png` (the path), `learn_word_light_1280.png` (a new word with its
sound), `learn_almost_dark_390.png` ("Almost: mind the Turkish letters"), `learn_cards_dark_1280.png` (My cards),
`learn_practice_light_1280.png` (the four buttons with their times), `learn_morning_light_1280.png`.
```
 lesson (AI) ─▶ lesson_problems (code) ─┬─ ok ─▶ 5 words ─▶ 4 kinds of exercise ─▶ grade (code) ─▶ cards
                                         └─ problems ─▶ back to the AI (max 3)                     │
 save anything (word / sentence / photo → OCR) ─▶ card (AI) ─▶ card_problems (code) ─▶ cards ◀──────┘
 cards ─▶ FSRS (dates) ─▶ Practice + morning count + streak
```

**5. Practice.** Do the lesson "Cranes and loads", and on the "type it" exercise write "yuk" instead of "yük". What
does it say? Then open My cards and search "site".

**6. New terms.**
- spaced repetition / التكرار المتباعد
- streak / أيام ورا بعض
- grading / التصحيح
- exercise / تمرين
- diacritics (ş ğ ü ç ö ı) / علامات الحروف التركي
- OCR (reading text in a picture) / قراءة الكلام من الصورة

## Lesson 141 — An assistant that does the safe jobs and asks before the risky ones (مساعد بيعمل الشغل الآمن ويسأل قبل الخطر)

**1. What we built and why.** Think of a good office assistant: when an RFQ email comes in, they put it on the board
and set a reminder without bothering you, but before *sending* an email, paying, deleting or installing they come and
ask. Automations work the same way. You say what should happen ("when an RFQ email comes from Delta Steel, add it to
the board and remind me in 2 working days"), the AI writes the rule, code checks it and shows a dry run with real
dates (Thu 10 Dec 10:15 → reminder Mon 14 Dec 10:15, skipping Friday and Saturday) before anything is saved. Each
automation is a column of blocks; risky ones are gold and say "asks you first". Every run is logged step by step with
one Undo. Settings → Automations → "Do everything without asking me" is off at the start and asks twice.

**2. The key code** — the one place that decides a risky step (`app/sidecar/automation/automation_app.py`):
```python
if s["step"] in A.ASKS:                                     # send, pay, delete, install, post
    allowed = who == "auto" or (yes is not None and i in yes)  # your yes, or "Do everything" on
    if not allowed:
        log.append({..., "state": "asks"}); continue        # waits on the screen with Yes / No
    if s["step"] not in CONNECTED:                          # e.g. Gmail sending not connected yet
        log.append({..., "state": "not connected"}); continue  # said in the log, never pretended
```

**3. Safety.** A rule with an unknown step, a missing detail, a bad time or a risky step not marked "asks" is never
saved. New automations start switched off. Risky steps are never done silently: until their connection is ready the log
says "not connected yet: nothing was sent". Undo reverses done steps newest first, and says plainly when something
already left the laptop. Two real bugs were found by the tests: a run that contained itself (it couldn't be sent back
to the screen) and a name clash in the answer.

**4. How it looks.** `docs/img/autos_dry_light_1280.png` (check it first), `autos_card_light_1280.png` (blocks, the
run log, Undo), `autos_settings_dark_1280.png` (the switch, off at the start).
```
 your words ─▶ rule (AI) ─▶ check (code) ─▶ dry run (real dates) ─▶ save (off) ─▶ on
 event / time ─▶ safe steps done ─▶ risky step: ask you ─┬─ yes ─▶ done (if connected)
                                                         └─ no  ─▶ "not done (you said no)"
 every run ─▶ log ─▶ Undo (newest first)
```

**5. Practice.** Make "every last working day at 16:00, note: send the monthly report". Read the dry run: which date
is the last working day of January 2027?

**6. New terms.**
- automation / أوتوماتيك (حاجة بتشتغل لوحدها)
- trigger (when) / المُحفّز (إمتى تشتغل)
- dry run / تجربة على الناشف (من غير ما يعمل حاجة)
- working day / يوم شغل
- undo log / سجل التراجع

## Lesson 142 — Letters, files and a home plan that adds up (جوابات وملفات ورسمة بيت حساباتها مظبوطة)

**1. What we built and why.** Two things. First, Automations now notice the world by themselves: every 5 minutes new
Gmail emails are read (only if reading is allowed) and each email starts the matching automations once; folders you
pick are checked every minute and only files that *arrive* count (like a secretary who reads the new post, not the old
pile). An email step now carries its exact text; with your yes (or "Do everything") it goes out through the same
Connections approval and Gmail path as the support helper, and the log says sent, or exactly why not. Second, the
whole home's first step: Design → Whole home, where you draw walls and rooms like AutoCAD (snap to 10 mm, corners,
straight lines, "4500 Enter"), add doors and windows, click anything to change it, and every area is worked out by code.

**2. The key code** — the overlap check that the test proved weak and that now is exact (`src/home/plan.ts`):
```ts
// cut both rooms by every corner's x and y line; a piece whose middle is inside both = shared floor
const xs = [...new Set([...a, ...b].map((q) => q[0]))].sort((x, y) => x - y);
const ys = [...new Set([...a, ...b].map((q) => q[1]))].sort((x, y) => x - y);
for (let i = 1; i < xs.length; i++) for (let j = 1; j < ys.length; j++) {
  const c: Pt = [(xs[i - 1] + xs[i]) / 2, (ys[j - 1] + ys[j]) / 2];
  if (inside(c, a) && inside(c, b)) return true;
}
```
- Before, a room pushed 100 mm into its neighbour along a shared side wasn't noticed: no corner was strictly inside.

**3. Safety.** An email is sent only after the approval for *that exact email* (Connections), only while sending is
allowed in Settings, and never when its text is empty. Gmail gives the newest emails each time; each email id starts
automations once. A copied file never overwrites another, Undo removes only the app's own copy, never your file.

**4. How it looks.** `docs/img/home_plan_light_1280.png`, `home_edit_light_1280.png`, `autos_card_light_1280.png`.
```
 Gmail (every 5 min) ─▶ new emails (once each) ─┐
 watched folders (every minute) ─▶ new files ───┼─▶ matching automations ─▶ safe steps done
 clock (every minute) ─▶ time rules ─────────────┘                        └─▶ email: your yes ─▶ Connections ─▶ Gmail
```

**5. Practice.** In Whole home, draw a 3 × 2 m room next to the flat by typing 3000, 2000, 3000 and closing it. What
is the new total? (126.00 m².)

**6. New terms.**
- trigger / المُحفّز
- watched folder / فولدر متراقب
- approval / موافقة
- snap / الالتصاق (النقطة بتمسك في أقرب ركن)
- overlap / تداخل

## Lesson 143 — A food planner that never guesses a price (مخطط أكل عمره ما يخمّن سعر)

**1. What we built and why.** Like a careful home cook with a nutrition book and a notebook of prices: Food plans
your week from what you like and avoid, makes one shopping list, counts calories and protein, and reads a photo of
the fridge to suggest dishes. The AI proposes (the plan, a meal in words, what a photo shows); code decides every
number from a food table (USDA FoodData Central, public domain, "about" values per 100 g). Prices are yours: a row has
money only when you typed your price per kg, so nothing is made up.

**2. The key code** — the shopping total is what you can add up yourself (`app/sidecar/food/food_app.py`):
```python
for f, g in grams.items():
    p = prices.get(f)                                   # your price per kg, or none
    rows.append({"food": f, "grams": round(g), "egp": round(p * g / 1000, 2) if p else None})
priced = [x["egp"] for x in rows if x["egp"] is not None]
return {"rows": rows, "egp": round(sum(priced), 2)}      # the sum of the rows as shown
```

**3. Safety.** Only foods in the table, 1–2,000 g each; a plan with an unknown food goes back to the AI with the exact
problem. The fridge photo goes to the laptop's own Photos model (127.0.0.1) and isn't kept. "tomatoes" now matches
tomato (a bug the test found).

**4. How it looks.** `docs/img/food_plan_light_1280.png`, `food_today_dark_390.png`.

**5. Practice.** Type your price for eggs (EGP per kg) and check that row: grams × price ÷ 1000.

**6. New terms.**
- calories / سعرات حرارية
- protein / بروتين
- shopping list / قايمة المشتريات
- food table / جدول الأكل (القيم الغذائية)

## Lesson 144 — A helper that points, never clicks (مساعد بيشاور، عمره ما يدوس)

**1. What we built and why.** Like a friend looking over your shoulder: press Ctrl+Shift+Space in any program, the
app takes a picture of the screen and shows it full screen. Draw a box around an error and ask "what does this mean?"
(SC1), or ask "where do I click to free space on C:" and it marks the place with an arrow; click it yourself, then
"Next step" takes a new picture (SC2). The laptop's own Photos model reads the picture; it never clicks for you.

**2. The key code** — the model's box is drawn only if it is a real box inside the picture (`screen_desk.rs`):
```rust
let (x, y, bw, bh) = (n("x")?, n("y")?, n("w")?, n("h")?);          // numbers ≥ 0, not NaN
if bw < 2.0 || bh < 2.0 || x + bw > w as f64 + 1.0 || y + bh > h as f64 + 1.0 { return None; }
if bw * bh > 0.8 * (w as f64) * (h as f64) { return None; }         // "the whole screen" isn't an answer
```

**3. Safety.** The picture stays in memory and is dropped when the helper closes; it goes only to the engine on this
laptop. The helper has no way to click or type. Windows' own capture (GDI) is used, so no new program is installed.

**4. How it looks.** `docs/img/screen_where_light_1280.png`, `screen_ask_dark_390.png`.

**5. Practice.** Open Settings, press Ctrl+Shift+Space, choose "Where do I click?" and ask "turn on night light".

**6. New terms.**
- screenshot / صورة الشاشة
- vision model / موديل بيشوف الصور
- overlay / طبقة فوق الشاشة

## Lesson 145 — Practise on the phone, one clock on the laptop (تذاكر على الموبايل، والساعة واحدة على اللابتوب)

**1. What we built and why.** Like doing homework at the café and handing it to the teacher later: the phone shows
"📚 Turkish: 17 cards today · Start" (LP1). You flip each card and press Again / Hard / Good / Easy, even with no
signal. The phone keeps each answer **with the time you gave it** and sends it to the laptop next time it can. Only
the laptop's scheduler (FSRS / نظام المراجعة) works out the next date, so there is one place that decides dates.

**2. The key code** — the laptop takes the first answer only (`learn_app.py`, `answer_phone`):
```python
row = L.d.db.execute("SELECT due FROM cards WHERE id=?", (cid,)).fetchone()
if req.get("rating") not in C.RATINGS:   out = {"error": "bad_rating"}
elif row is None:                         out = {"error": "no_item"}   # card deleted on the laptop
elif row[0] > C.utc(now).isoformat():     out = {"error": "not_due"}   # already answered after this time
else:
    L.d.answer(cid, req["rating"], now)   # reviewed at the time Ali tapped, not when it arrived
    out = {"done": cid}
```
And the phone (`phone_side.rs`) sends answers **before** it asks for the new list, and forgets an answer only when
the laptop says "done" or refuses it for good; "busy" or a lost line means try again next round.

**3. Safety.** If the reply is lost, the phone sends the answer again. The laptop sees the card already moved on
(`not_due`), so a card is never reviewed twice. The test found this case: my stand-in laptop in the generator ignored
time, so it was fixed to work like the real one, and this is said openly. Only the card words and button times go to
the phone, through the paired, encrypted link.

**4. How it looks.** `docs/img/learn_phone_morning_light_390.png`, `learn_phone_card_dark_390.png`,
`learn_phone_done_light_390.png`.

**5. Practice.** Turn on airplane mode, answer 3 cards, turn it off, then open Learn on the laptop: the count went down by 3.

**6. New terms.**
- sync / مزامنة (إن الجهازين يبقوا زي بعض)
- offline / من غير نت
- timestamp / ختم الوقت
- idempotent / لو اتبعت مرتين ما يحصلش حاجة زيادة

## Lesson 146 — Outside tools with a doorman (أدوات برّه وعليها بوّاب)

**1. What we built and why.** Think of a building doorman (بوّاب): visitors may look around the lobby freely, but
anyone who wants to move furniture needs the owner's OK, every time. MC1 lets the app's AI use outside tools like
Notion or GitHub through **MCP** (Model Context Protocol / بروتوكول بيخلي الذكاء الاصطناعي يكلّم الأدوات). When
you add a tool, the app starts it, reads the list of everything it can do, and sorts each action into "Reads (free)",
"Asks you first" or "Never". Nothing runs until you choose "OK: reading only" or "OK: reading + changes (each asks)".

**2. The key code** — every step the AI wants goes through the one gate (`mcp_desk.rs`, `run`):
```rust
let Some(step) = self.step(server, tool, args) else { return Ran::Refused("unknown_action") }; // only listed actions
match self.check(&step) {                                   // action_gate.rs decides, and logs it
    Verdict::Refuse { why } => return Ran::Refused(why),    // off, read-only, payments, passwords, stopped
    Verdict::Allow => {}                                    // reading: runs at once
    Verdict::Ask { kind, .. } => {
        if !ask(&step, kind) { return Ran::Refused("ali_said_no"); }  // the Allow-once card in the chat
        self.state.lock().unwrap().1.press_allow(&step)?;   // the tap is for THIS exact step
    }
}
self.state.lock().unwrap().1.may_run(&step)?;               // used once, right before it runs
```

**3. Safety.** The key (token) goes to Windows Credential Manager, never into `mcp.json`, never to the AI; a key typed
into the command box is refused. A tool's own labels can only make a step stricter. If a tool later shows new
actions on "Check again", it goes off until you OK it again. "Stop all outside tools now" survives a restart (a bug
the test found and fixed). The test found one mistake of mine too: I expected an action named "whoami" to be
reading, but the rule says a name that doesn't say what it does asks first, so the test was corrected and the rule kept.

**4. How it looks.** `docs/img/mcp_ok_dark_1280.png` (the OK, with what it may do), `mcp_chat_light_390.png`
(the Allow-once card), `mcp_add_light_1280.png`.

**5. Practice.** Add Notion with your integration key, choose "OK: reading only", then ask in the chat "what's in my
Site visits database in Notion?". Then ask it to add a page and watch it be refused (reading only).

**6. New terms.**
- MCP / بروتوكول ربط الأدوات
- token / مفتاح دخول (زي الباسورد للبرامج)
- read-only / قراءة بس
- action gate / البوّاب اللي بيقرر يسمح ولا يسأل

## Lesson 147 — One box for every idea (صندوق واحد لكل فكرة)

**1. What we built and why.** Like one drawer where you throw every note, with a helper who sticks a label on each.
The idea inbox (IB1, IB2) takes typed text, a link or a photo. The AI suggests up to 6 tags; you can change them.
There are no folders: you find an idea later by a word or a tag, in any Arabic spelling. "Make it a task" turns an
idea into a reminder (a date + Automations' `remind`).

**2. The key code** — the AI's tags are cleaned by code before they are kept (`ideas_desk.rs`):
```rust
for t in tags {
    let t = t.trim().trim_start_matches('#').split_whitespace().collect::<Vec<_>>().join(" "); // "#  crane  yard" → "crane yard"
    let n = t.chars().count();
    if n == 0 || n > 24 || t.chars().any(|c| c.is_control()) { continue; }       // empty, too long, hidden marks
    if out.iter().any(|o| o.to_lowercase() == t.to_lowercase()) { continue; }    // the same tag once
    out.push(t);
    if out.len() == 6 { break; }                                                  // at most 6
}
```

**3. Safety.** Ideas and their photos stay in the app's folder on the laptop. A photo must really be a picture (its
first bytes are checked) and at most 10 MB. Delete asks first. The test once took 278 s because it built a 10 MB
photo for every case; now it builds one and reuses it (0.3 s).

**4. How it looks.** `docs/img/ideas_light_1280.png`, `ideas_dark_390.png`.

**5. Practice.** Add "2nd crane yard in 6th October" with the tag "yard", then search "Yard" and "اكتوبر".

**6. New terms.**
- tag / وسم (كلمة تعليم)
- inbox / صندوق الوارد
- reminder / تذكير

## Lesson 148 — A whole home you can draw and furnish (بيت كامل ترسمه وتفرشه)

**1. What we built and why.** Like an architect's paper plan (step 1) with cut-out furniture you can slide around
(step 2). Design → Whole home: draw walls like AutoCAD (corners snap, "4500 Enter" for an exact wall), rooms add up
their own areas (the example: 7 rooms = 120.00 m²), and doors and windows sit on walls. Now the Furniture tool puts a
wardrobe, bed, desk, TV unit or bookcase (made from boards), or a sofa, fridge, table… (bought) in any room. Every
board-made piece goes into ONE cutting list for the whole home: parts, sheets, edge tape and hardware.

**2. The key code** — a piece is checked against the room, the walls, the doors and the other pieces (`furniture.ts`):
```ts
const fp = footprint(f);                                     // its rectangle on the plan (turned if 90°/270°)
if (!rectInRoom(fp, r.poly)) p.push(`${f.id}: outside_${r.name}`);
if (overlaps(fp, wallBox)) p.push(`${f.id}: into_wall_${w.id}`);          // walls have thickness
if (swingBoxes(w, o.at, o.w).some((b) => overlaps(fp, b))) p.push(`${f.id}: in_the_swing_of_${o.id}`);
if (overlaps(footprint(a), footprint(b))) p.push(`${a.id} and ${b.id} overlap`); // touching is fine
```
A wardrobe is a row of the kitchen's own units (its sections fill the width exactly), so its parts and hinges come
from the same tested code as the kitchen.

**3. Safety.** Real wood is cut from this list, so code makes every number, never the AI. 10,000 random rooms (+ a
held-out 10,000) are checked against a separate 25 mm grid model: 0 wrong, 83 % different shapes. The test caught my
own example's sofa standing in the door's swing, and my wrong hinge count (the TV unit's 900 mm section has 2 doors).

**4. How it looks.** `docs/img/home_furniture_light_1280.png` (the plan), `home_cut_dark_390.png` (the list),
`home_furn_props_light_1280.png` (a piece pushed into a wall shows red with the words).

**5. Practice.** Add a bookcase in Bedroom 1, make it 1,200 mm wide, and read how the White melamine row changes.

**6. New terms.**
- floor plan / مسقط أفقي
- footprint / المساحة اللي القطعة واخداها على الأرض
- door swing / مساحة فتح الباب
- cutting list / قايمة التقطيع

## Lesson 149 — Walk into the plan (ادخل جوّه الرسمة)

**1. What we built and why.** Like turning a paper plan into a cardboard model you can look into (step 3). The same
plan now shows as **3D** (turn it with the mouse), **Dollhouse** (from above with no roof; click a room to fly in)
and **Walk** (eye height 1.6 m; W A S D to walk, drag to look). Click a door to open it; a door that would hit
furniture stays shut and says what is in the way.

**2. The key code** — a wall stands up from the plan with exact holes for its doors and windows (`home3d.ts`):
```ts
for (const o of [...os].sort((a, b) => a.at - b.at)) {
  if (o.at > s) out.push([s, o.at, 0, H]);                           // full-height wall up to the opening
  if (o.sill > 0) out.push([s0, s1, 0, Math.min(H, o.sill)]);       // under a window
  if (o.sill + o.h < H) out.push([s0, s1, o.sill + o.h, H]);        // above the door / window
  s = Math.max(s, o.at + o.w);
}
if (s < L) out.push([s, L, 0, H]);                                   // the rest of the wall
```

**3. Safety.** Nothing here changes Ali's data; it only draws. 10,000 random homes (+ held-out) are checked against
separate models: the wall pieces cover each wall exactly minus its holes (whole mm²), each door leaf is the door's
width and turns to its own side, floors add up to each room's area, and where you may stand matches: 0 wrong, 87 %
different. The test found a real edge case: touching the END of a wall stopped you, touching its side didn't.

**4. How it looks.** `docs/img/home_3d_light_1280.png`, `home_dollhouse_light_390.png`, `home_walk_light_1280.png`.

**Found by the Windows build:** the maths file was first called `home3d.ts` next to the screen `Home3D.tsx`.
Windows sees those as the same name, so the installer could not be built. It is now `geometry3d.ts` (and
`homeRender.ts` is `renderScene.ts`); a new test stops any two files from differing only by capital letters.

**5. Practice.** Put the wardrobe in front of Bedroom 1's door on the plan, then try to open that door in 3D.

**6. New terms.**
- 3D model / مجسّم
- dollhouse view / منظر بيت العروسة (من فوق من غير سقف)
- hinge / مفصلة
- collision / تصادم (الحيطة بتوقفك)

## Lesson 150 — A photo of a room that isn't built yet (صورة لأوضة لسه ما اتبنتش)

**1. What we built and why.** Like a photographer standing in the doorway of a finished room (step 4, HR1). Click a
room → "Render this room", or walk to where you like and press "Render this view". The same path tracer as the
kitchen (Quick 64 passes / Best 2,000 passes at twice the size) follows the light from each window into the room.

**2. The key code** — one path-tracing loop for the kitchen and the home (`studio/render.ts`), and where to stand:
```ts
export async function renderWith(canvas, build, materials, quality, onStep, stop) { … }   // the one loop
export function renderPhoto(canvas, job, …) { return renderWith(canvas, () => photoScene(job…), …); }  // kitchen
export function renderHome(canvas, h, shot, …) { return renderWith(canvas, () => homePhotoScene(h, shot), …); } // home
// roomCamera: 600 mm in from the corner that sees the most, looking at the farthest corner, on a free spot
```

**3. Safety.** Rendering only draws; nothing is sent anywhere. Stop keeps what was traced; Save never overwrites.
Every random room (10,000 + held-out) gets a render spot that is really free and inside it (an empty room always
has one). Honest note: here, without a graphics card, a render reaches only a few passes (grainy); the real picture
quality and time must be measured on the PX13.

**4. How it looks.** `docs/img/home_render_light_1280.png` (stopped early on this computer).

**5. Practice.** Render Bedroom 2 at Best on the PX13 and write down how long it took.

**6. New terms.**
- render / تصيير (صورة واقعية من الكمبيوتر)
- path tracing / تتبّع مسار الضوء
- pass (sample) / لفّة حساب

## Lesson 151 — Drawings an engineer can open (رسومات يفتحها المهندس)

**1. What we built and why.** Like the drawings an architect hands to a contractor (step 5, HD1). "Save PDF" makes an
A3 file: page 1 the plan at a standard scale (1:50 for the example) with every wall's length and the room table
(sizes, areas, total 120.00 m²); page 2 every wall seen from the front with its doors and windows. "Save DXF" makes a
file AutoCAD opens, on layers WALLS, DOORS, WINDOWS, DIMENSIONS, ROOMS, ELEVATIONS.

**2. The key code** — the PDF is written by the app itself, with an exact table of where each part starts (`drawings.ts`):
```ts
let out = "%PDF-1.4\n";
const offs: number[] = [];
objs.forEach((o, i) => { offs.push(out.length); out += `${i + 1} 0 obj\n${o}\nendobj\n`; });  // remember each start
const xref = out.length;                                                                    // the table of starts
out += `xref\n0 ${objs.length + 1}\n0000000000 65535 f \n` + offs.map((o) => `${String(o).padStart(10, "0")} 00000 n \n`).join("");
out += `trailer\n<< /Size ${objs.length + 1} /Root 1 0 R >>\nstartxref\n${xref}\n%%EOF\n`;
```

**3. Safety.** The laptop saves only a real PDF (starts "%PDF-1.", ends "%%EOF") or DXF under those names, in
Documents/Super App/Design, never overwriting. 10,000 random homes (+ held-out) are read back: every wall face, cap,
window line and door swing is where a separate model says; the PDF's table of starts is exact. The test caught two
real faults: the title overlapped the drawing, and with many walls the "walls from the front" page ran off the paper.
Note: the PDF's built-in font has no Arabic letters, so an Arabic room name shows as "?" in the PDF (it is right in
the DXF and on screen); an Arabic font in the PDF is a later step.

**4. How it looks.** `docs/img/home_drawing_plan.png`, `home_drawing_walls.png`.

**5. Practice.** Save the DXF and open it in AutoCAD (or any free DXF viewer); turn off the ROOMS layer.

**6. New terms.**
- scale 1:50 / مقياس رسم ١:٥٠ (١ سم على الورق = ٥٠ سم في الحقيقة)
- elevation / واجهة (الحيطة من قدام)
- layer / طبقة
- DXF / صيغة رسم أوتوكاد

## Lesson 152 — Say it, or trace it (قولها، أو ارسم فوق الصورة)

**1. What we built and why.** Two quick starts (step 6). **Say it** (HV3): type "3-bedroom flat 12 × 10 m" (Arabic
digits work too) → the AI proposes rooms → code checks them → the plan appears, ready to adjust. **Trace a picture**
(HV2): open a photo of a plan; click two points you know (a wall's ends) and type the real length; the picture gets
its scale, so walls drawn over it have real sizes.

**2. The key code** — the AI's plan is accepted only if its rooms fill the outline exactly (`sayIt.ts`):
```ts
for (rooms i < j) if (roomsOverlap(a.poly, b.poly)) p.push(`${a.name} and ${b.name} overlap`);
const used = rooms.reduce((s, r) => s + areaMm2(r.poly), 0);            // exact mm², no rounding
if (used !== W * D) p.push(`the rooms fill ${used / 1e6} m² of the ${(W * D) / 1e6} m² outline: no gaps`);
// a door only where two rooms share at least 1 m of wall; it is put in the middle of that shared part
```
If anything is wrong, the exact problems go back to the AI (up to 3 tries); nothing changes until it is right.

**3. Safety.** The AI only proposes; code decides. The picture stays in the window only (not copied or sent).
10,000 phrasings (+ held-out) of the outline are read exactly (99.5 % different), and 10,000 random plans and broken
ones (a gap, an overlap, a tiny room, a door between rooms that don't touch) are judged the same as a separate 250 mm
grid model (100 % different shapes).

**4. How it looks.** `docs/img/home_say_light_1280.png`, `home_trace_dark_390.png`.

**5. Practice.** Type "شقة ١٢ × ١٠ متر ٣ أوض" and Plan it; then trace a photo of your own flat's plan.

**6. New terms.**
- outline / الإطار الخارجي (مقاس الشقة كلها)
- scale from a known length / المقياس من طول معروف
- prompt / الطلب اللي بنبعته للذكاء الاصطناعي

## Lesson 153 — Tidy a folder, and undo it (رتّب فولدر، وارجع في كلامك)

**1. What we built and why.** Like a helper who sorts the papers on your desk into labelled boxes, shows you the
boxes before touching anything, and can put every paper back. Files → pick Downloads → "Suggest groups": the AI
reads the names and suggests groups (Sokhna site, Invoices, Terex AC 100, Turkish lessons); files it isn't sure about
stay. Rename a group or move a file, see before → after with counts and sizes that add up, then "Move them".
"Undo all", or "Put back" one file. "Find exact copies" lists true copies (same fingerprint); only when you press
Delete do they go to the Recycle Bin, and Undo brings them back.

**2. The key code** — a copy goes to the bin only if it is still byte-for-byte the file that stays (`organizer.py`):
```python
if not os.path.isfile(g["keep"]) or sha256(g["keep"]) != g["sha256"]:
    log["skipped"].append({"path": path, "why": "the file that stays has changed"}); continue
if sha256(path) != g["sha256"]:
    log["skipped"].append({"path": path, "why": "not an exact copy any more"}); continue
bin_(path)   # Windows' Recycle Bin ("allow undo"); Undo finds it there by its original path and puts it back
```

**3. Safety.** Only folders inside your own user folder (never Windows, programs, AppData, a whole drive or the app's
own data); a plan with any path outside the folder is refused before anything moves. Nothing is overwritten ("name
(2)"); a file open in another program is skipped and named. The undo log is written before the first move.
10,000 random folders (+ held-out) on a real disk: every move matches a separate model, Undo brings every byte back,
copies match a content model, and a changed copy is never deleted. Honest note: the real Recycle Bin is Windows-only;
here it was tested with a stand-in that writes the same "$I/$R" files Windows does — check once on the PX13.

**Found by the Windows build:** the first rule refused any folder with "AppData" anywhere in its path, so on a
Windows computer whose temporary folder lives in AppData even a normal test folder was refused. Now only the AppData
(and hidden ".something") folder directly inside your user folder is refused; the test runs with real Windows paths.

**4. How it looks.** `docs/img/files_groups_light_1280.png`, `files_plan_dark_1280.png`, `files_copies_light_390.png`.

**5. Practice.** Organize a copy of your Downloads folder, then press Undo all and check every file is back.

**6. New terms.**
- fingerprint (SHA-256) / بصمة الملف
- Recycle Bin / سلة المحذوفات
- undo log / سجل الرجوع

## Lesson 154 — "Waiting for your OK", on the phone or the laptop (مستني موافقتك، من الموبايل أو اللابتوب)

**1. What we built and why.** Like a secretary who prepares a letter but never posts it without your signature
(PA3). When you ask from the phone for something that changes or sends (a new Notion page, a price to remember),
the laptop doesn't do it yet: it keeps that exact step as "Waiting for your OK", with every detail. Press Yes on
the phone or on the laptop; whichever comes first runs it once; the other press changes nothing. If the laptop
sleeps, the phone now says "Your laptop is asleep or off · I'll answer when it wakes" (PA4).

**2. The key code** — the step leaves "waiting" BEFORE it runs, so two presses can't run it twice (`pending_actions.rs`):
```rust
let a = l.iter_mut().find(|a| a.id == id).ok_or("no_item")?;
if a.state != "waiting" { return Err("already_answered"); }   // the second press (other device) stops here
a.state = if yes { "running".into() } else { "declined".into() };
self.keep(&l);                                                 // on disk first
// … then, only on Yes: run exactly that step (the action gate checks it again)
```

**3. Safety.** Reading still runs at once; anything that changes waits. The step's details are shown exactly as they
will be sent, and the action gate checks the step again when you press Yes (if the tool is off, or you pressed Stop,
it doesn't run). 10,000 random runs (+ held-out) on the laptop and 10,000 (+ held-out) on the phone: no step ever
ran twice or without a Yes.

**4. How it looks.** `docs/img/actions_phone_dark_390.png`, `actions_laptop_light_1280.png`.

**5. Practice.** From the phone, ask "add tomorrow's Ahmadi visit to my site visits in Notion"; answer Yes on the
laptop; then press Yes on the phone too and see that nothing happens twice.

**6. New terms.**
- pending action / خطوة مستنية موافقة
- once only (idempotent) / مرة واحدة بس
- race (two presses at once) / سباق بين ضغطتين

## Lesson 155 — Your files as a table, like Notion (ملفاتك كجدول، زي نوشن)

**1. What we built and why.** Like a card index for a filing cabinet: the papers stay in their drawers, but each
has a card you can sort and label (LC6). Files → Library: every file in a folder is a row with Project, Crane, Type,
Date and Tags. Type and Date come from the file itself; "Fill with AI" guesses Project, Crane and Tags from the
names; click any cell to change it. See it as a Table, a Board by project, or a Gallery. Nothing on disk moves.

**2. The key code** — what the AI may fill, and what it may not (`fileRows.ts`):
```ts
if (!have.has(name) || name in out) continue;                       // only files that are really there, once
const crane = str(f.crane, 60);
// a crane is kept only if the file's own name says it (no invented machines)
out[name] = { project: str(f.project, 60), crane: crane && name.toLowerCase().includes(crane.split(" ")[0].toLowerCase()) ? crane : "", … };
```
Your own changes are marked "by Ali" and the AI never writes over them.

**3. Safety.** Only the app's own list (organizer/props.json) changes; the files are never touched, and only files
inside your own folders can be listed. The test found a real bug: an invisible direction mark (from Arabic text)
stayed inside a project name; it is now removed by the same cleaner the safety gate uses. 10,000 random AI answers
(+ held-out): no unknown file and no invented crane ever got through.

**4. How it looks.** `docs/img/files_lib_table_light_1280.png`, `files_lib_board_dark_390.png`.

**5. Practice.** Open Documents in Library, press Fill with AI, then change one Project and press Fill again: yours stays.

**6. New terms.**
- metadata / بيانات عن الملف (مش جوّاه)
- board view / عرض لوحة (أعمدة)
- gallery / معرض

## Lesson 156 — The app works on your PC, and you can always stop it (التطبيق بيشتغل على جهازك، وتقدر توقفه في أي لحظة)

**1. What we built and why.** Like a careful assistant at your desk: you say "rename the Sokhna photos by date and put
them in a Photos folder", it writes the whole plan on paper first (every rename), asks before touching a folder or
app it hasn't used ("Always / Just this job / No"), and only after your one "Do it" it works, ticking ✓ each line. A
step that installs or changes settings still asks on its own. Stop it three ways: the red Stop (it stays on top of
every app), Ctrl+Alt+Backspace, or push the mouse into the top-left corner.

**2. The key code** — every step goes through the one safety gate, and a No always wins (`pc_desk.rs`):
```rust
for s in &job.steps {                       // Ali said No to a folder: the whole plan is refused, even inside an allowed one
    if let Some(f) = s.folders().into_iter().find(|f| inside(f, &job.no_folders)) { return Err(format!("you said No to {f}")); }
}
let (covered, asks_alone) = gate.press_plan(&steps)?;   // LC4: one OK covers the ordinary steps, once each
// while running: if Stop → nothing more; else gate.may_run(step) → do it (never over a file) → ✓
```

**3. Safety.** Nothing is deleted here; a rename or move never writes over a file (a taken name stops that step). The
action gate decides everything (PC5): passwords and payments refused, a folder or app not allowed is refused. Tests on
a real disk standing in for C:\ (10,000 jobs + held-out, 63 % different) found two real bugs: a No inside an allowed
folder was ignored, and (while adding the Stop window) the screen helper's window was missing from the app's window
permissions, so on the real PC its own buttons could not reach the app. Both fixed, each with a test. Honest note:
typing into other apps is not built yet, and the corner stop and the Stop window can only be tried on Windows.

**4. How it looks.** `docs/img/pc_plan_light_1280.png`, `pc_running_dark_1280.png`.

**5. Practice.** Copy three photos into a test folder and ask PC control to rename them by date; press Stop in the middle.

**6. New terms.**
- plan / خطة
- always on top / فوق كل البرامج
- permission (capability) / صلاحية

## Lesson 157 — A shelf of ready-made skills (رف مهارات جاهزة)

**1. What we built and why.** Like a bookshop putting 173 recipe cards on a shelf in your kitchen: they are there,
but none is used until you take it down. Ali asked for the 13 popular skill collections (taste-skill, impeccable,
security-audit, diagram-design, superpowers, mattpocock, ponytail, anthropics (with frontend-design), ui-ux-pro-max,
claude-mem, agent-skills, caveman, humanizer). `scripts/vendor_skills.py` copies them into
`app/sidecar/skills-library/`, each pinned at an exact commit with its LICENSE and a SOURCE.md. On first start the
app adds every one to Settings → Skills, **switched off**, marked "From the skill library: <collection>".

**2. The key code** (`skills_store.rs`, `install_library`):
```rust
for sk in collection["skills"] {                              // every skill on the shelf (library.json)
    if st.library_done.contains(&name) { continue; }          // offered once: never back after Ali removed it
    st.library_done.push(name.clone());
    if self.list().iter().any(|r| r.name == name) { skipped.push(..); continue; } // Ali's own skill wins
    let r = unpack_path(&lib.join(col).join(&name))           // the SAME checks as "Add skill"
        .and_then(|u| self.add(u, false, &format!("library:{col}")));             // remembers where it came from
    match r {
        Ok(n) => { added += 1; st.off.push(n); }              // added switched OFF
        Err(e) => skipped.push((name, format!("{e:?}"))),     // told, not hidden
    }
}
```

**3. Safety.** Licences: only MIT / Apache-2.0 (two Anthropic skills with another licence were left out; the
licences screen now lists all 13). Every skill passes the same checker as a skill Ali adds himself; 6 were left out
with the reason (a description over 1,024 letters, a link instead of a file, no header). No images, videos, files over 1 MB or the
authors' own test files; nothing runs until Ali switches a skill on, and a skill's programs still ask before running. If Ali already
has a skill with that name (he had `humanizer`), his is kept.

**4. How it looks.** `docs/img/skills_library_light_1280.png`, `skills_library_dark_1280.png`.

**5. Practice.** Open Settings → Skills, find `frontend-design`, read its File tab, switch it on, and ask the chat
for a landing page. Then switch it off again.

**6. New terms.**
- vendored copy / نسخة محفوظة عندنا
- pinned commit / نسخة متثبتة برقمها
- licence / رخصة

## Lesson 158 — An assistant that writes first, like Claude Duet (مساعد بيكلمك الأول)

**1. What we built and why.** Like a good office manager: they don't wait for you to ask. They walk in and say
"Delta Steel hasn't paid, 9 days late, shall I write the reminder?" — and they never send anything without you. The
app now watches what you ticked (Gmail, the Excel folder, papers, Attune; websites once the in-app browser exists),
writes first in **Needs you** (side bar, with a number) and on the phone, stays quiet at night and at Friday prayer,
and learns what matters to you — but every learned thing is a rule you can see, Keep or Remove.

**2. The key code** — the rules are applied by code, Ali's own first, and a "no" wins (`duet.rs`, `offer`):
```rust
if !s.sources.get(&n.source).copied().unwrap_or(false) { return Offer::SourceOff; } // not ticked: never read
if s.told.contains_key(&n.key) { return Offer::Again; }                                // told once only
for r in rules {                                    // your rules first, then learned ones
    match r.effect.as_str() {
        "mute" => return Offer::Muted(r.id.clone()),                                  // "Stop telling me this"
        "min_days" if n.days.map_or(false, |d| d < r.days) => return Offer::Muted(..), // "only after 7 days"
        "daily" if !n.urgent => daily = true,                                         // learned: once a day
        "urgent" => n.urgent = true,                                                  // learned: comes at night too
        _ => {}
    }
}
let at = if daily { next_daily(..) } else if n.urgent { now } else { s.quiet.next_open(now) }; // Egypt time
```

**3. Safety.** Nothing is sent, paid, signed or deleted here: Do it either opens the chat with the facts ("…don't send
it; show it to me first") or puts a prepared step in "waiting for your Yes", where the action gate checks it again. The
money is checked by code (net + VAT = total, or the message says the sums don't add up); when the AI reads a mail, any
number it writes that isn't in the mail makes the answer be dropped. Only ticked sources are read; nothing leaves the
laptop. Tests: 10,000 sheets + 10,000 held-out (100 %), 10,000 file names + held-out (100 %), the phone link 10,000 +
held-out (100 %), a real .xlsx with real date cells. The generator found a real date bug (a stray "7" before a date was
read as a date) — fixed. The Windows build found another real bug: renaming "Report.pdf" to "report.pdf" was refused
because Windows ignores letter case — fixed in pc_desk.rs.

**4. How it looks.** `docs/img/duet_needs_light_1280.png`, `duet_settings_dark_390.png`, `duet_phone_dark_390.png`.

**5. Practice.** Make a small Excel file with Invoice No · Client · Total · Due date · Status, put a due date last week
and "Unpaid", save it in your Excel folder, and wait 5 minutes: Needs you should say who hasn't paid and how many days.

**6. New terms.**
- proactive / بيبادر من نفسه
- quiet hours / ساعات الهدوء
- rule / قاعدة
- learned rule / قاعدة اتعلمها لوحده

## Lesson 159 — Your own browser inside the app, and a password only when you say so (متصفح جوه التطبيق، وباسورد بس لما تقول)

*Ali's LC1 + LC9 (OK 2026-12-09) and DU-U3 (the assistant's websites, OK 2026-12-12).*

**1. What we built and why.** Analogy: you give the office boy a copy of the key to **one** building, and he checks the
mailbox there every morning at 9. He never gets the key to the building next door, even if it looks the same, and he
can't read what's written on the key. **Real:** Settings → Sites lists the sites the agent may use. **Open** shows the
real site in the app's own browser window; you sign in yourself, once, and the window keeps the sign-in like any
browser. If you set a time (e.g. 09:00), the assistant opens the site in a hidden window at that time every day
(Egypt time; if the laptop was asleep, once when it wakes, "ran late"), reads the page, and tells you in **Needs you**
only what is new ("Spare-parts order #5531 shipped; arrives Sunday 13 Dec."). **Save my password** is only there when
you press it: Windows keeps the password, encrypted (Credential Manager); the app's code types it, on that exact https
site only; the AI never sees it.

**2. Key code** (`app/desktop/src-tauri/src/sites_store.rs`, `sites_desk.rs`):
```rust
let host = self.gate.lock().unwrap().fill_saved_password(page_url)?; // the gate: exactly that https site, or no
let v = self.secrets.get(&format!("SuperApp/site/{host}"))?;        // from Windows, never from a file
let p = serde_json::to_string(password);   // the password goes in as a JSON string: a " or </script> can't break out
let ch = changed(&self.lines, &new);       // new lines only, compared cleaned (Eastern digits, spaces, invisible marks)
if ticking(line) { /* "Last updated 09:14", "5 minutes ago": a clock, never news */ }
if nums(&ai).iter().all(|n| page.contains(n)) { ai } else { first_lines } // the AI's line only if every number is on the page
.on_navigation(move |u| !desk.caught(u.as_str())) // the page's text comes back by an address that can't exist; caught, never opened
```
- Line 1 is the **one** place that decides "may the password be typed here?" (the gate, Lesson 106).
- The site window has **no permissions** in the app (its name is in no permission file; a test checks), so a website can
  never call the app. Its text comes back by asking to open `https://superapp-return.invalid/<one-time code>#text`,
  which the app catches. A page can't fake it without the one-time code.

**3. Safety.**
- Address: only https; `parts.example.com` is read as https; http, other ports, `user@host`, and look-alike letters
  (a Cyrillic "е" instead of "e") are refused. A redirect to another site → nothing is read or told.
- Password: never in `sites.json`, never in the AI's messages, never in the screen after Save (the box is emptied; a
  shot test checks the page). Removing a site forgets its password too. Payments are still refused by the gate.
- Signing in on its own: only the scheduled check, only with a password you saved, only on that site. Without one, you
  get "Signed out of … · open it and sign in" (once a day).
- Honest limit: the window path itself (WebView2 opening, reading, typing) runs only on Windows; here it is tested by
  running the two scripts in Node on a stand-in page and by the Windows build. It still needs a try on the PX13.
- Tests (`tests/sites.rs`, seed 1… and held-out 7,000,000,000…): 10,000 + 10,000 each, **0 wrong**:
  addresses 99.2 % different shapes, pages 80.8 %, notices 82.8 %; check times 1.8 % (there are only ~180 kinds of
  moment: before / at / late / done, said openly). The password-typing script: 10,000 nasty passwords (quotes, `\`,
  `</script>`, emoji, line separators) typed exactly into the right box. Broken versions caught: a "www." added
  (191/499), exact-text compare (177/499), the AI's number unchecked (114/499), UTC instead of Egypt time (234/499).
- Two generator mistakes fixed openly: a "second copy" of a line that a removed copy cancelled out (the expected list
  was wrong, not the code); the shape label was too coarse (it now names the lines added).

**4. How it looks:** `docs/img/sites_settings_light_1280.png` (and `_dark_`, `_390`), `sites_save_*` (asked once),
`sites_add_*`, `sites_needs_*` (the website message in Needs you).
```
Settings → Sites → [Open] → you sign in once ─┐
                   time 09:00                  ├→ 09:00 hidden window → read → new lines? → AI one line → code checks numbers → Needs you
[Save my password] → Windows (encrypted)  ─────┘   (sign-in form + saved password → the app's code types it, that site only)
```

**5. Practice task:** in `tests/sites.rs` → `page_changes_exact`, add a page line `Updated 2 hours ago` and predict:
is it news? Then add `Balance 48,450` → `Balance 48,950`. Run `cargo test --test sites page_changes`.

**6. New terms.**
- in-app browser / متصفح جوه التطبيق
- sign-in (session cookie) / تسجيل الدخول (الكوكي اللي بتفتكرك)
- credential manager / خزنة الباسوردات بتاعة ويندوز
- permission (capability) / صلاحية
- one-time code (nonce) / كود بيتستخدم مرة واحدة
- redirect / تحويل لموقع تاني
- change detection / اكتشاف التغيير

## Lesson 160 — Tasks that run at their own time, and wait for your Yes (مهام بتشتغل في وقتها، وبتستنى موافقتك)

*Ali's LC2 (WT1) + LC3 (WD2), OK 2026-12-09.*

**1. What we built and why.** Analogy: you leave the office boy a note: "Every working morning at 9, look at the tenders
board and tell me what's new; draft a letter if one fits, but don't post anything without me." He does exactly the
note, comes back with a short report, and the letter waits on your desk for your signature. If he was off sick on
Thursday, he does it once on Sunday morning and tells you it's late; he doesn't do it three times. **Real:**
Automations → **Your tasks**: a name, your instruction, a time (Egypt), and days (every day, Egypt's working days
without Friday, Saturday and official holidays, or days you pick). At the time, the laptop runs the instruction as one
chat turn with the app's tools, including the new **read_site** tool (reads a site from Settings → Sites with your
own sign-in). Like a phone message, anything that changes something waits as one exact action for your Yes; the gate
still refuses payments. The report comes to **Needs you** (new source "Your tasks"); "Where I saw it" opens the chat.

**2. Key code** (`app/desktop/src-tauri/src/agent_tasks.rs`, `agent_desk.rs`):
```rust
Days::Working => !matches!(weekday(d), 4 | 5) && holidays.binary_search(&d).is_err(), // Fri, Sat, holidays off
let s = last_slot(t, now, holidays)?;          // the LATEST time it should have run (not every missed one)
if t.last_run_ms >= s || s < t.made_ms { return None; }   // done already, or made after that time
Some((s, now - s > LATE_AFTER_MS))             // late = more than 30 minutes after its time
if !self.tasks.start(&t.id, slot) { continue; }  // marked BEFORE running: a crash never runs it twice
desk.tools.defer.store(true, ..);                // outward steps wait for Ali's Yes (like the phone)
Err(e) if is_wait(&e) && now - slot < RETRY_MS => self.tasks.unstart(..) // engine busy: try again next minute
```
- The holidays come from the app's one list (`tools/hijri.rs`) with Ali's calendar choice in Settings → Dates.

**3. Safety.**
- The instruction is the plan; the run's words say "do exactly this, nothing more", and LC3's rule (send, submit,
  sign-up, buy → wait for Yes; never pay) is enforced by code (the defer + the gate), not only by the words.
- `read_site` only reads, only the sites you added, and says so in its description; a sign-in page means "Ali needs to
  sign in once", it never guesses a password.
- A task made or switched on after today's time waits for the next one (no surprise run of an old time).
- Tests (`tests/agent_tasks.rs`): exact cases with real dates (Thursday 10 Dec → Sunday 13 Dec; 7 Jan Coptic
  Christmas off); 10,000 schedules + 10,000 held-out (seed 5,000,000,000…) against a plain day-by-day count:
  **0 wrong**, 97.5 % different shapes; broken versions caught: UTC instead of Egypt time (719/1999), holidays
  forgotten (6/1999 — holidays are only ~15 days a year, so the exact 7 Jan case guards it too). An existing
  assistant gets the new source on, and Ali's own "websites off" is kept.
- Said openly: two of my first test lines were wrong, not the code ("site" fits only one name; a day sent twice now
  counts once instead of being refused).
- Honest limit: a real run needs the laptop's model; here the run path is tested up to the chat desk.

**4. How it looks:** `docs/img/tasks_list_dark_390.png` (and light, 1280), `tasks_add_*`.
```
09:00 working day → read_site / Excel / files → report → Needs you: "New crane tenders: 1 waiting for your Yes"
                                              └→ drafted email waits (Yes on the phone sends it; No drops it)
```

**5. Practice task:** in `due_once_and_late_once`, make a task for "Days I pick: Friday" at 13:30 and predict when it
first runs after Thursday 10 Dec 2026 09:00. Run `cargo test --test agent_tasks due_once`.

**6. New terms.**
- scheduled task / مهمة متجدولة
- working day / يوم شغل
- official holiday / إجازة رسمية
- ran late / اتأخرت (اشتغلت متأخر)
- defer (wait for approval) / تستنى الموافقة
- retry / تحاول تاني

## Lesson 161 — The assistant clicks and fills on your sites, and asks before it sends (المساعد بيدوس ويكتب في مواقعك، وبيسألك قبل ما يبعت)

**1. What we built and why.** Like an office helper sitting at your laptop with your supplier portal open: you say
"request 2 of part A-77/2". The helper opens the request page, types the part number and the quantity — no need to
ask you for that — but before pressing **Request a quote** they turn to you: "I'm about to send this, OK?". And if the
page asks for money or a card number, they stop: "you pay yourself". Now the assistant has a `site_act` tool that does
exactly that on the sites you added in Settings → Sites: **go** (a page of the same site), **click**, **type**,
**select**, **enter**. Clicking and typing run at once; a step that sends, submits, signs up, orders, books, confirms
or deletes waits for your **Allow once** (on the laptop) or your Yes in "waiting for your Yes" (phone, daily tasks).
It never pays and never types passwords.

**2. The key code** — one place decides what a step is (`sites_store.rs`, `act_kind`):
```rust
let w = act_words(&a.target);                       // invisible marks gone, أ/إ/آ→ا, ى→ي, ة→ه, ٠١٢→012, lower case
if PAY.iter().any(|p| has(&w, p)) { return Refuse("payments_never"); }        // pay, checkout, card number, ادفع…
match a.act.as_str() {
    "type" | "select" => if SECRET_BOX.iter().any(|p| has(&w, p)) { Refuse("passwords_never") } else { Type },
    "enter" => Outward("submit"),                     // Enter in a box sends its form
    "click" => if SIGN_IN.iter().any(|p| has(&w, p)) { Click }                // "Sign in" is not a send
               else { longest(OUTWARD, &w).map_or(Click, Outward) },          // "Cancel order" = delete, not order
    "go" => if go_url(&a.target, host).is_some() { Go } else { Refuse("other_site") },  // same site only
    _ => Refuse("unknown_step"),
}
```
`has` matches whole words, so "My orders" is a plain click but "Order" asks. The same check runs again when you tap
Yes (`run_pending`), so a waiting step changed on the way can't turn into a payment.

**3. Safety.**
- Payments, card numbers, IBAN and checkout are refused before anything opens; passwords, PINs and codes are never
  typed by the AI (only your saved password, typed by the app's own code, LC9).
- Steps stay on the site you added: a `go` to another host, `http://`, or `//other.site` is refused.
- The page runs in a hidden window with no permissions (it can't call the app); the result comes back only through
  the one-time return address with a random 32-letter code.
- The tool tells the truth about what ran: "done 3 of 3", or "stopped: couldn't find “Send” (done 1 of 3)" — a target
  it can't find stops the rest, nothing is guessed. A hidden button is never clicked; a password box is never typed in.
- Tests (`tests/site_acts.rs`): exact cases; **10,000 steps + 10,000 held-out, 0 wrong** (70.8 % different shapes,
  HARD: case, alef/ya/ta forms, tashkeel, invisible marks, line breaks, emoji, Arabic and English); a plain-English
  broken classifier is caught in 757/1999. The page script ran in Node on **10,000 + 10,000 held-out stand-in pages:
  exact** values typed, clicks, form sends, missed targets and steps done. The tool through the tool box: no question
  for clicks, the card for a send, No = not run, payment/password/other site refused with no question, phone → waits
  once, Yes runs once, a forged waiting payment is refused at Yes.
- Said openly: one generator case made "Buy" + "now" = "Buy now", which the rule rightly treats as paying — fixed in
  the generator, not the code. The longest-phrase rule was a real fix found while writing the cases ("Cancel order"
  was named "order" on the card).
- Honest limit: the real WebView2 window (clicking on a live site) has not run on the PX13 yet.

**4. How it looks:** `docs/img/site_act_light_1280.png` (and dark, 390):
```
"On the supplier portal, request 2 of part A-77/2"
 🌐 Read Spare-parts supplier portal
 ┌ On Spare-parts supplier portal: send? ───────────────┐
 │ 1. open /rfq  2. type “A-77/2” into “Part number”     │
 │ 3. type “2” into “Quantity”  4. click “Request a quote” │
 │ [Allow once]  [No]                                     │
 └───────────────────────────────────────────────────────┘
```

**5. Practice task:** in `steps_exact`, add a case for a button "تأكيد الطلب" (confirm the order) and predict what it
gives (hint: two outward words; the longer phrase wins, and both are 1 word…). Run `cargo test --test site_acts steps_exact`.

**6. New terms.**
- step / خطوة
- click / تدوس (كليك)
- form submit / إرسال الفورم
- whole-word match / مطابقة الكلمة كاملة
- allow once / اسمح مرة واحدة
- stand-in page (fake page for tests) / صفحة بديلة للاختبار

## Lesson 162 — Tasks like Claude Duet: what waits on you, what's running, what's next (المهام زي Claude Duet)

**1. What we built and why.** Think of a manager's tray on a desk: "waiting for your signature", "being done now",
"coming up", "finished". Ali asked for the tasks screen to be "exactly like Claude Duet in everything", and picked
**TLD**. Now Automations → **Tasks** has five lists: **Waiting on you · Active · Upcoming · Resolved · All**. Tap a
task and it opens like a chat thread: your instruction at the top, each run's report under it (oldest first), and a
**Needs your decision** card with exactly what will be sent and **Allow once · Edit first · Not now**. Only you tap
**Mark complete**. **All** holds Scheduled (a switch per task) and Archived, and **Pause all scheduled tasks** (also in
Settings → Assistant) stops every timed run while Run now still works.

**2. The key code** — one place decides which list a run is in (`agent_tasks.rs`):
```rust
pub fn run_waits(r: &Run) -> bool {
    r.done_ms == 0                                   // Ali hasn't tapped Mark complete
        && (!r.actions.is_empty() || r.waiting > 0   // it left steps for his Yes
            || r.failed)                             // or it couldn't run
}
// a run that only reported (nothing to decide) is resolved by itself
let upcoming = if paused { vec![] } else {
    tasks.iter().filter(|t| !t.archived && t.on && Some(t.id.as_str()) != running) // not off, archived or running now
        .filter_map(|t| next(t).map(|n| (n, t))).collect()                          // sorted by next time
};
let all = waiting.len() + active.len() + upcoming.len() + resolved.len();           // the numbers add up
```
The screen's preview copies the same rule (`agent.ts` `board`), and a test keeps them giving the same answer.

**3. Safety.**
- The decision card runs the exact waiting step through `actions_answer`, which checks it again (the action gate,
  and for website steps `check_acts`): a payment can't sneak in. Not now = nothing happens.
- Each run remembers which waiting steps it made (`actions`), so a card shows under the run that made it, never another.
- Archived tasks never run; bringing one back (or switching it on) doesn't run the times missed meanwhile.
- Paused is kept on disk, so a restart doesn't silently resume.
- Tests: `tests/agent_tasks.rs` exact lists + the kept list (complete once, archive, pause survive reopening);
  **10,000 boards + 10,000 held-out, 0 wrong**, 94.4 % different shapes; a broken rule caught in 1047/1999.
  `tests/agent.test.ts`: the sample's numbers (1 + 1 + 2 + 2 = 6), Allow once, Mark complete, pause, archive.
  `scripts/shot_tasks.cjs`: lists, thread, card, All, pause, New task — light/dark, 1280/390, all checks passed.
- Said openly: the mock-up counted Resolved 1 / All 5, but by the agreed rule the "No new tenders" run (nothing to
  decide) is resolved too, so the real screen shows **Resolved 2 / All 6**. Two look bugs were found in the shots and
  fixed (the waiting dot took the gold-button style; the phone row squeezed its second line).
- Honest note: this follows Claude Duet's public guides (lists, Allow once, only you mark complete, Pause all). I
  can't open the Duet app from here; a screenshot from Ali would let me match every label.

**4. How it looks:** `docs/img/tasks_list_light_1280.png`, `tasks_thread_*`, `tasks_all_*`, `tasks_add_*`.
```
Tasks                                    [New task]
(Waiting on you · 1) (Active · 1) (Upcoming · 2) (Resolved · 2) (All · 6)
● New crane tenders  Gmail · send the interest email for 311/2026   [Review]
● Supplier order status  working on it now…
```

**5. Practice task:** in `lists_exact`, add a run with `failed: true` and `done_ms: 5` and predict its list (hint:
Mark complete wins). Run `cargo test --test agent_tasks lists_exact`.

**6. New terms.**
- waiting on you / مستنيك
- active / شغّال دلوقتي
- upcoming / جاي
- resolved / خلص
- archive / أرشيف
- pause all / إيقاف الكل مؤقتًا
- decision card / كارت القرار

## Lesson 163 — The assistant drafts your reply first, and taps your shoulder (المساعد بيكتب الرد قبل ما تطلب، وبينبّهك)

**1. What we built and why.** A good secretary reads a price request and puts the reply on your desk *already
written* — with a sticky note where only you know the answer ("price?"). And when something new arrives, they knock
on the door instead of waiting for you to look. Now: (1) when Gmail brings a mail that needs an answer (a price
request, a question, a payment matter), the laptop's model drafts the reply **before** you press anything; code checks
it; you see "Ready for you: Gmail · send the reply to Nile Build" on the message. (2) A **Windows notification**
appears when new messages reach Needs you — titles only, each message once; a switch in Settings → Assistant turns it off.

**2. The key code** — the AI writes, code checks the exact things (`duet_desk.rs`):
```rust
let have: BTreeSet<String> = toks(&mail).into_iter().collect();     // the mail's whole numbers (commas dropped)
let bad: Vec<_> = toks(&draft).into_iter().filter(|n| !have.contains(n)).collect();
if !bad.is_empty() { return Err(format!("these numbers are not in the mail: {}…", …)); }  // told to the model once
if let Some(a) = addresses(&draft).find(|a| !mail.contains(a)) { return Err(…); }        // no invented address
// Do it on a draft with a part only Ali knows → the chat, never straight to sending
Answered::Prepared(p) if p.detail.contains(FILL_IN) => Ok(json!({ "chat": … })),
```
Whole numbers matter: an invented "10 days" is not hidden inside the mail's "100 t".

**3. Safety.**
- Nothing is sent by itself. A complete draft goes to "waiting for your Yes"; Yes sends **exactly** that email through
  the Connections gate (sending must be allowed for Gmail; the approval is for those exact bytes).
- A draft with "[Ali: fill in]" (a price only you know) opens in the chat to finish together; the send step also
  refuses any email that still has the mark, whatever path it came by (tested with a forged waiting step).
- Wrong twice (an invented number or address) → no draft; Do it opens the chat as before.
- The notification shows titles only (amounts in the detail stay in the app), each message once; messages there at
  start or while it was off don't pile up later.
- Tests (`tests/duet_drafts.rs`): exact cases; **10,000 drafts + 10,000 held-out, 0 wrong** (78 % shapes; English and
  Arabic mails, Eastern digits, thousands commas, invented prices, look-alike numbers, other addresses); a plain
  check is caught in 975/1999; judge → draft → Do it → Yes sends the exact card; notifications once / titles / off.
- Found while checking the screenshot and fixed: a draft with "[Ali: fill in]" could have gone to "waiting for your
  Yes" and been sent unfinished. The rule and its test now stop that.
- Licences: the notification plugin (tauri-plugin-notification 2.8.1, the same as the phone app) and its parts are MIT
  or Apache-2.0.
- Honest limit: the real Windows notification and a real Gmail send need the PX13 with Gmail connected.

**4. How it looks:** `docs/img/duet_draft_light_1280.png` (and dark, 390); Settings → Assistant has the switch.
```
Nile Build asked for a price                                [Urgent] [Gmail]
▼ Ready for you: Gmail · send the reply to Nile Build (nothing is sent until you say Yes)
   To: rfq@nilebuild.example · Subject: Re: RFQ 100 t crawler · … Our price is [Ali: fill in].
[Show the draft] [Where I saw it] [Not now] [Stop telling me this]
```

**5. Practice task:** in `drafts_exact`, add a draft that writes the date as "14/12" and predict the result (hint:
is "12" a whole number in the mail?). Run `cargo test --test duet_drafts drafts_exact`.

**6. New terms.**
- draft / مسودة
- placeholder (fill-in mark) / علامة "املأها"
- notification / إشعار
- whole-number check / فحص الأرقام الكاملة
- approval for exact bytes / موافقة على نفس الرسالة بالظبط

## Lesson 164 — The app changes itself, like Claude, and can always go back (التطبيق بيعدّل نفسه زي Claude، وتقدر ترجع دايمًا)

**1. What we built and why.** Think of a builder renovating your office. A good one first shows you a drawing
("this is how the wall will look"), waits for your OK, builds it in a **mock-up room** next door, has an inspector check
everything, and only then moves it into your real office. If you don't like it, they put the old wall back. Now the
Super App works the same way on **its own code** (Ali's picks SI-1…SI-5 and LC5):
1. You write the change in words in Settings → Changes ("Make the bookings list show the customer's phone number").
2. The laptop's model reads the code it needs and shows a **preview page** + "What I understood". Nothing has changed yet.
3. **OK, build it** → it writes the change on a **copy** (a Git branch in its own folder / فرع في Git), never on the app you use.
4. **Every test** runs on the copy, and the change must add **at least one new test** of its own (P1).
5. It shows **what changed** (each file, +lines −lines). **Switch it on** → the copy becomes the real code.
6. **Back to before** → Git makes a new step that undoes it (a revert), so even the undo can be undone.

**2. The key code** — the model writes; code checks the exact things (`self_change.rs`):
```rust
let path = check_path(&e.path)?;                    // inside the app's folder only; never .git, .env, keys, build folders, "C:"
let Some(text) = &e.text else { return Err("never_delete") };   // removed features go to archive/, never deleted
if n < o { return Err("removes_tests") }            // a test may never be taken away ("never fix the test")
if out.tests_added == 0 { return Err("needs_new_test") }       // P1: the change proves itself
let good = run.ok && run.failed == 0 && run.passed > 0;        // one failing test → not switched on, with its name
if c.red && c.oks < 2 { return Err("needs_second_ok") }        // SI-5: a safety-rule change needs your OK twice
git merge --ff-only change/<id>     /   git revert --no-edit <commit>   // switch on  /  back to before
```

**3. Safety.**
- The app you use is never touched until you press Switch it on, and only if **all** tests passed.
- **Red changes (SI-5):** the files with the rules that ask before send, pay and delete (`action_gate.rs`,
  `pending_actions.rs`, `connections.rs`, `sites_store.rs`), privacy (phone link, window permissions, `tauri.conf.json`),
  backups, and this rule file itself show in red and need **two OKs**.
- The model can't pick the test command (the app's own `npm test` + `cargo test` are fixed in code), can't write a
  secret file, can't write outside the folder (`..`, `C:\…`, `/…` refused, and a path piece with `:` is refused, which
  on Windows could point to another drive), and can't delete a file or a test.
- The preview page runs **no code**: scripts, event handlers (`onclick=`), frames and outside links or pictures are
  refused, and it is shown in a frame with scripts switched off.
- One change at a time; with no source folder chosen, nothing can change.
- Tests (`tests/self_change.rs`): exact cases (the bookings example from the approved page), stages, a stand-in model
  (invented files dropped, a preview with a script sent back once with the problem named, a change with no new test
  sent back), a **real Git run** (copy → tests → switch on → back to before gives the exact bytes back), and the
  generator: RESULTS_HERE.
- **Found by the Windows build and fixed:** Windows' usual Git setting rewrites line endings (`\n` → `\r\n`) when it
  writes files, so the switched-on file wasn't byte-for-byte what was tested. The app's own Git now never rewrites
  them (`core.autocrlf=false`, in the one place it runs Git). A source folder with changes not saved in Git is refused
  in words before anything is copied.
- **Honest limits:** on the PX13 this needs a Git copy of the app's code plus the build tools (Rust, Node), and making
  the new installer after a change is not automatic yet. Built and tested here, not yet on the real laptop with the
  real model. A test whose *checks* get weaker (but not fewer) is not caught by code: the tests and your second look are.

**4. How it looks:** `docs/img/changes_light_1280.png` (and dark, 390), `docs/img/changes_tested_*.png`.
```
Make the bookings list show the customer's phone number
Preview: nothing changed yet   ┌ Crane | Customer | Phone | Days ┐
What I understood  1. A Phone column after Customer  2. Number from the customer card  3. Tap to copy
[OK, build it] [Change something]
⚠ Also ask me before sending a WhatsApp message — tests 414/414 ✓ — needs your OK twice   [Switch it on] [No]
Phone column in Bookings — tests 412/412 ✓                                                [Back to before]
```

**5. Practice task:** in `rules_exact`, add `check_path("docs/notes:hidden.md")` and predict the answer (hint: what
does a `:` mean in a Windows path?). Run `cargo test --test self_change rules_exact`.

**6. New terms.**
- source code / الكود الأصلي للبرنامج
- branch (a copy to try things) / فرع (نسخة للتجربة)
- commit (a saved step) / خطوة محفوظة
- revert (undo as a new step) / رجوع كخطوة جديدة
- sandbox (a box where nothing can run) / صندوق مقفول
- proof by tests / إثبات بالاختبارات

## Lesson 165 — From a change to a new installer, inside the app (من التعديل لبرنامج تثبيت جديد، جوه التطبيق)

**1. What we built and why.** Lesson 164 changed the app's *code*. But the app you run is a built program, like a
printed book: changing the manuscript doesn't change the book on your shelf until it is printed again. Settings →
Changes → **Make the new app** is the printing press: it checks the tools, gets the code if you don't have it, builds
the new installer, and **Install the new app** (after your Yes) replaces the old one. Your data stays.
1. **Build tools on this laptop:** Git, Rust, Node.js, C++ build tools, each ready or missing. Missing → **Install**
   asks first, then uses Windows' own installer (winget) with a fixed line.
2. **Get the app's code:** a GitHub address + an empty folder → Git copies it (signing in to GitHub in the browser
   once if the code is private), and that folder becomes the source.
3. **Make the new app:** fixed steps: copy the engines from this app, pack Python from its fixed list, `npm ci` if
   needed, `npx tauri build`, then pick the newest `…-setup.exe`.

**2. The key code** (`self_change.rs`):
```rust
pub fn clone_url(u: &str) -> Result<String, &'static str> {          // only https://github.com/<owner>/<repo>
    let rest = u.trim().strip_prefix("https://github.com/").ok_or("not_github_https")?;   // no http, no other site
    let parts: Vec<&str> = rest.trim_end_matches('/').trim_end_matches(".git").split('/').collect();
    if parts.len() != 2 || !parts.iter().all(|p| ok(p)) { return Err("not_a_repo"); }     // no user:key@, no ../, no ;
    Ok(format!("https://github.com/{}/{}.git", parts[0], parts[1]))
}
let steps = build_steps(&app_dir, has_node_modules, windows);      // the steps are fixed in code, never the model's
newest_installer(&files)                                           // only "...-setup.exe", newest first
```

**3. Safety.**
- Installing a tool and installing the new app are the risky steps: each **asks first** in words, and only Ali's tap
  runs it. The commands are fixed in code; the AI never writes them.
- A clone address with a key or password in it, `http://`, another site, or odd characters is refused.
- The clone goes only into a new or empty folder, so nothing of Ali's is written over.
- Everything runs without a black window (the shared `quiet`). The one window on purpose is the installer itself, and
  the "no black windows" test now lists it as allowed.
- Tests: `make_app_exact` (steps, installer choice, addresses, winget lines), `changes.test.ts`, `shot_changes`
  (ask before installing a tool, the ready installer, ask before installing the app).
- **Honest limits:** the real build takes 20–40 minutes and needs ~15 GB free. It is not tried on the PX13 yet. The
  C++ build tools are large (several GB). It builds the normal app (not the Tester build).

**4. How it looks:** `docs/img/changes_make_*.png`, `docs/img/changes_make_ask_*.png`.
```
Make the new app
Build tools on this laptop:  Git: ready · Rust: ready · Node.js: ready · C++ build tools: missing [Install]
[Make the new app]  → "The new installer is ready: Super App_0.9.1_x64-setup.exe"  [Install the new app]
"Install the new Super App now? This app closes while it installs. Your data stays."  [Yes, install it] [No]
```

**5. Practice task:** in `make_app_exact`, add `clone_url("https://github.com/alydibiky/SUPER-APP-.git.git")` and
predict whether it passes (hint: how many times is `.git` taken off?). Run `cargo test --test self_change make_app`.

**6. New terms.**
- build (turn code into a program) / بناء البرنامج
- installer / برنامج التثبيت
- clone (copy the code from GitHub) / نسخ الكود
- winget (Windows' own app installer) / مثبّت البرامج بتاع ويندوز
- build tools / أدوات البناء

## Lesson 166 — PC control types into your apps, but never presses Send by itself (التطبيق بيكتب في برامجك، بس عمره ما يبعت لوحده)

**1. What we built and why.** Like dictating to a typist sitting at your PC: "write this note in Notepad and save
it, then write the crew a WhatsApp message." The typist types it all, but before pressing **Enter** in WhatsApp
(which sends) they look at you. Now a PC control plan can have two new steps:
- **type**: text into an app's window, such as "Type “Sokhna lift 14 Dec…” in Notepad";
- **key**: one key (Tab, Ctrl+S, Enter…), such as "Press Ctrl+S in Notepad".

Your one OK on the plan covers typing and ordinary keys (LC4). **Enter / Ctrl+Enter can send**, so they ask on
their own (PC2). Each app is asked the first time (Always / Just this job / No), like folders.

**2. The key code** (`pc_desk.rs`, `win_type.rs`):
```rust
"key" => if SEND_KEYS.contains(&k) { "press_send" } else { "press_key" }   // the gate: Send → asks alone; press → plan
if let Some(w) = no_type_window(app) { return Some(w); }           // sign-in, password, bank, payment windows: never
if let Some(k) = secret_kind(&s.text) { return Some(if k == "card" { "payments_never" } else { "passwords_never" }); }
for piece in units.chunks(40) {                                     // 40 letters at a time…
    check(h)?;                                                      // …only if the SAME window is still in front
    send(&unicode_keys(piece))?;                                    // Windows' own keyboard input; Arabic works
}
```

**3. Safety.**
- Passwords, PINs, codes and card numbers are never typed. Windows titled sign-in / password / bank / payment /
  checkout are refused.
- It types only into a window of an app you allowed. If you click another window while it types, it **stops**: it
  never types into the wrong window.
- Only fixed keys are allowed: no Alt+F4, no Ctrl+A (select all, then typing, would wipe text), no Win+R.
- The checks run again right before each step, and the three Stop ways (PC4) still work.
- **Found by the new generator and fixed in the one shared place** (`memory_store::card_like`, used by memory, chats
  and PC control): a card number written next to other numbers ("INV 291 4111 1111 1111 1111") wasn't seen as a
  card. Now every run of neighbouring digit groups is checked. A test keeps it (`card_next_to_other_numbers`), and
  ordinary numbers (a phone number, an invoice total) are still not mistaken for cards.
- Tests: `typing_exact` (window names, refused texts and keys, the plan: 4 covered + Enter asks alone, No to an app
  stops it, nothing sent without Yes); **10,000 typing steps + 10,000 held-out, 0 wrong** (72 % shapes; HARD: Eastern
  digits, invisible marks, double spaces, line breaks, capital letters, secrets hidden inside normal text); a broken
  rule (Enter covered by the plan) is caught. The Windows typing code compiles for Windows (checked here with the
  Windows target); real typing needs the PX13.

**4. How it looks:** `docs/img/pc_typing_*.png`.
```
The plan: 6 steps
1. ○ Open the app Notepad
2. ○ Type “Sokhna lift 14 Dec: 2 × 100 t crawler, crew at 07:00” in Notepad
3. ○ Press Ctrl+S in Notepad
4. ○ Open the app WhatsApp
5. ○ Type “We arrive at Sokhna at 07:00 on 14 Dec.” in WhatsApp
6. ○ Press Enter in WhatsApp (this can send: it asks you first)
```

**5. Practice task:** in `typing_exact`, add `no_type_window("PayPal Checkout - Chrome")` and predict the answer.
Then try `"Payroll.xlsx - Excel"` (hint: whole words only). Run `cargo test --test pc_desk typing_exact`.

**6. New terms.**
- keyboard input / إدخال من الكيبورد
- window in front / الشباك اللي قدام
- key shortcut / اختصار كيبورد
- covered by the plan / داخل في موافقة الخطة
- asks on its own / بيسأل لوحده

## Lesson 167 — A video editor inside the app: you say it, the AI plans it, code checks the seconds (محرر فيديو جوه التطبيق)

**1. What we built and why.** Like telling a film editor: "make a 45-second post from this 3-minute site video, with
Arabic subtitles and our logo." The editor writes down which moments to keep (0:12 → 0:24, 0:51 → 1:06, 1:40 → 1:58),
you check that the seconds add up (12 + 15 + 18 = 45), and they cut it. Now the app's **Video** screen does that
(Ali's picks VI1 = L3 + V1; VI4-N: no FFmpeg):
1. **Choose a video** → the app reads its length, size and loudness (to find silences), and the Transcriber writes its
   words (for subtitles).
2. You say what you want → **Make the plan** → the laptop's model picks the parts; **code checks** them.
3. **Make it** → the new video, made by **Windows' own video engine** (WebCodecs in WebView2, Media Foundation
   underneath), saved as a **new file** in Documents/Super App/Videos. The original is never changed.
4. **Open the timeline** → move a part's start or end, or change the frame (Reels / Square / YouTube / WhatsApp);
   the same checks run again.

**2. The key code** — the model plans; code decides (`video_plan.rs`):
```rust
if p.from < 0.0 || p.to > duration { return Err("part … is outside the video") }   // inside the video
if p.len() < MIN_PART - EPS { return Err("part … is shorter than 0.5 s") }          // EPS: 56.45 − 55.95 = 0.4999…
v.sort_by(…); if w[1].from < w[0].to { return Err("parts overlap at …") }            // in order, no overlap
let parts = if a.remove_silences { without_silences(&sorted, quiet, 0.15) } else { sorted };  // silences out first
if (total - asked).abs() > TOLERANCE { return Err("the parts add up to 40.00 s, not the 45 s asked") }  // told to the model
subtitles: retime(cues, &parts)                                                     // the Transcriber's words, new times
crop: cover(src_w, src_h, 1080, 1920)                                               // fill the frame, no stretching
```
In the screen (`videoEngine.ts`): each decoded frame's time is mapped to the new video (`mapTime`), drawn into the
frame with the logo, subtitles and text, and encoded H.264. The sound's kept stretches are joined and encoded AAC
(Opus where AAC can't be made). mp4box.js (BSD-3) reads the MP4; mp4-muxer (MIT) writes it. Both are pinned, with
kept copies in `app/desktop/vendor/npm`.

**3. Safety.**
- Nothing is overwritten: the original is only read, and a new name never replaces a file (`… · 45 s · reels (2).mp4`).
- The app reads only a video Ali picked in this run (`video_source` refuses any other path), and saves only bytes that
  start like an MP4.
- No FFmpeg (Ali's VI4-N): everything uses Windows' own engine, nothing is downloaded. Licences: 485 parts, 0 not safe.
  We did **not** use mediabunny (mp4-muxer's successor) because it is MPL-2.0.
- Tests:
  - `tests/video_plan.rs`: the approved 3:00 → 45 s example; Arabic and English lengths ("٤٥ ثانية", "1:30", "2
    minutes"); the model told the exact problem once; **10,000 plans + 10,000 held-out, 0 wrong** against a plain
    10 ms-step model (72.8 % shapes).
  - **Found by the generator and fixed:** a part of exactly 0.5 s was dropped by computer rounding.
  - `scripts/test_video_engine.cjs` (real Chromium WebCodecs) makes a 10 s video whose frames carry their own number,
    cuts it, and reads the numbers back. Every one of the 135 frames is the right source frame, the length is 4.50 s,
    the frame is 360×640, the silence is found at exactly 4.00–5.50 s, and the sound is 4.50 s.
  - `scripts/shot_video.cjs`: light/dark, 1280/390, all checks passed.
- **Honest limits:** not yet tried on the PX13 with a real phone video and the real model. Very long videos take
  minutes and memory. Music needs a file you choose (not added to the screen yet). Two found and fixed in the
  screenshots: the table was cut on the phone, and "What I understood" now says when the parts are yours.

**4. How it looks:** `docs/img/video_plan_*.png`, `docs/img/video_timeline_*.png`.
```
Plan: 3:00 → 45 s
Part             Length
0:12 → 0:24      12 s
0:51 → 1:06      15 s
1:40 → 1:58      18 s
Total            45 s
What I understood: the 3 best moments · silences removed · Arabic subtitles · logo top right · 1080×1920 Reels
[Make it] [Open the timeline]
```

**5. Practice task:** in `approved_example_and_rules`, add `asked_length("نص دقيقة")` (half a minute) and see what it
gives today. Should it be 30 s? That would be a new rule and a new test.

**6. New terms.**
- frame (picture size) / مقاس الصورة
- timeline / الخط الزمني
- encode / decode / تحويل الفيديو لملف / فكّه
- silence detection / اكتشاف السكوت
- subtitles / ترجمة مكتوبة على الفيديو
- crop / قصّ أطراف الصورة

## Lesson 168 — Testing Attune on your phone, in plain words (اختبار Attune على موبايلك بكلام عادي)

**1. What we built and why.** Like hiring a tester who sits with your phone: you say "check that adding 250 to the
budget gives the right total". They write the steps, you read them, then they tap through Attune while you watch the
list tick. When something is wrong they show you a screenshot and say exactly what was different. Before pressing
anything that sends, pays or deletes, they ask. Now the side bar has **Attune tests** (your pick QA2, QU1–QU8):
- **Your tests**, each with its last result and **Run**.
- **New test (say it):** the AI writes the steps (open, tap, type, check, go back, wait); you can change any line.
- **Run:** the phone does the steps, the list ticks ✓ / ✗ live, and the phone's picture shows next to it.
- **The report:** "Step 5: expected 1,250 · the screen said “Total: 1,025 EGP”", with every step's screenshot kept.

**2. The key code** — the engine taps; code decides what may run (`attune_test_desk.rs`):
```rust
pub fn step_flag(s: &StepJ) -> Flag {
    match s.kind.as_str() {
        "open" | "tap" => match act_kind(&Act { act: "click".into(), target: s.a.clone(), .. }, "") {  // the website rules:
            ActKind::Outward(w) => Flag::Ask(w),                         // send, submit, approve, confirm, delete → ask
            ActKind::Refuse("payments_never") => Flag::Ask("pay"),        // Pay asks first here (QU6)
            _ => Flag::Go },
        "type" => if secret_kind(&s.a).is_some() { Flag::Refuse(…) } … // passwords, codes, card numbers: never typed
```
The Python runner (`sidecar/attune_test/attune_test_app.py`) pauses before each step that asks. It waits for Ali's
Allow once / Skip it, then goes on.

**3. Safety.**
- A step that sends, pays, deletes, approves or confirms asks while it runs. The rule is shared with website actions,
  in one place.
- Passwords, PINs, codes and card numbers are never typed (also in a "Password" or "Card number" box).
- A test is kept only when every step is understood and it checks something; the AI is told the exact problem once.
- adb (Google's tool) downloads only after Yes: 8.2 MB, checked by size and SHA-256, unpacked only inside the app's
  tools folder. Its licence is Google's, so it is downloaded, not shipped.
- Screenshots are served only from the app's own reports folder.
- Tests:
  - `tests/attune_tests.rs`: exact rules; the AI writing steps (stand-in model); **the whole path for real** on the
    made-up sample app (save → run → pause at "tap Send report" → Skip → 10 of 12, step 5 got 1,025, the last result
    kept); **10,000 steps + 10,000 held-out, 0 wrong** (62 % shapes); a broken rule caught in 517/1999.
  - Python: the engine's 2,500-case tests + the runner's 3.
  - `tests/attune_tests.test.ts` and `scripts/shot_attune_tests.cjs`: light/dark, 1280/390, all checks passed.
- Said openly: one of my own Python test lines expected the wrong screen after a skipped Save (the engine was right).
- **Honest limits:** not yet run on your real phone with Attune. Typing Arabic through adb doesn't work (adb types
  English letters and digits only; the step says so in words). The phone picture shows each step's screenshot, not
  live video.

**4. How it looks:** `docs/img/attune_new_*.png`, `attune_ask_*.png`, `attune_report_*.png`.
```
Attune tests · Your tests · 2     Budget total ❌ 10/11 · Sat 07:40 [Run]     Add a task ✅ 5/5 [Run]
New test (say it): [check adding 250 …] [Write the steps] → The test the AI wrote · 11 steps — change any line
Step 12: “tap Send report” — This can send, pay or delete something in Attune. Run this step? [Allow once] [Skip it]
FAILED: 10 of 12 passed · Step 5: expected 1,250 · the screen said “Total: 1,025 EGP”
```

**5. Practice task:** add a line "tap Approve budget" to a test and predict which step number asks first. Then try
"type 1234 in the PIN box" and see what the check says.

**6. New terms.**
- automated test / اختبار أوتوماتيك
- step / خطوة
- adb (Android Debug Bridge) / أداة توصيل الموبايل بالكمبيوتر
- USB debugging / تصحيح الأخطاء عن طريق USB
- screenshot / صورة الشاشة

## Lesson 169 — Drag the video's parts, add music, and library answers that look like Claude's (اسحب أجزاء الفيديو، ضيف موسيقى، وإجابات المكتبة بشكل منظم)

**1. What we built and why.** Think of a strip of film on a table: you can slide a piece along, or trim its ends with
scissors. The Video screen's timeline now works like that (VI1, your pick L3, "fine-tune on a timeline"):
- **Drag a gold part** to move it. **Drag its dark edges** to make it longer or shorter. A small line shows "Part 2:
  0:51 → 1:01" while you drag, and the table and total change when you let go.
- **Music:** "Music: none · Choose a sound file" (mp3, m4a, wav…). Before this, the AI's plan could say "music",
  but nothing was ever mixed in. That was a real bug: the screen never gave the engine a sound. Now the picked file is
  mixed in quietly under the voices. If the plan wants music and you picked none, it says so.
- **Show in folder** next to "Saved: …".
- **Library answers** (📖 from your books) now look like chat answers: bold, headings, lists and tables. Before, they
  were one plain block of text. Each 📖 chip stays exactly where it was written.

**2. The key code** — one rule for every drag (`src/video.ts`):
```ts
export function dragPart(parts, i, grip, ds, dur) {
  const lo = i > 0 ? parts[i - 1].to : 0;                    // can't go over the part before…
  const hi = i < parts.length - 1 ? parts[i + 1].from : dur; // …or the part after, or the video's end
  if (grip === "from") from = Math.min(Math.max(r1(p.from + ds), lo), p.to - 0.5); // ≥ 0.5 s long
  else if (grip === "to") to = Math.max(Math.min(r1(p.to + ds), hi), p.from + 0.5);
  else { from = Math.min(Math.max(r1(p.from + ds), lo), hi - len); to = from + len; } // move keeps the length
```
After you let go, the laptop runs the same check as typed numbers (`video_check`). The library chips: each 📖 becomes
a private mark while the formatting is read, then becomes its chip again. So a "*" or "|" in a book's title can never
turn into bold text or a table.

**3. Safety.**
- Music: only the file you picked can be read (the same "picked in this run" list as the video), at most 200 MB. The
  original video and the music file are never changed; the new video is a new file.
- Show in folder opens only files inside Documents › Super App (the same rule as the chat's file cards).
- The formatting never builds HTML from the answer's text, so nothing in an answer can run as code.
- Tests:
  - `tests/videoDrag.test.ts`: exact examples (12 + 15 + 15 = 42 s), **10,000 random drags + 2,500 held-out, 0
    wrong**, all 24 kinds of drag seen. Two broken versions of the rule were caught (2/2).
  - `tests/citedMarkdown.test.ts`: **10,000 HARD answers + 2,500 held-out, 0 wrong**. They mix headings, lists,
    quotes, bold, Arabic-Indic page numbers, Windows line breaks, and titles with "|", "*", "_". A broken version (chips
    left inside the Markdown) was caught.
  - `scripts/shot_video.cjs`: a real mouse drag, the music row, "Show in folder"; light/dark, 1280/390, all passed.
  - `scripts/shot_library.cjs`: all passed.
- Said openly: my first shape count in the drag test said 36. Only 24 are possible (one part is always "first"), so
  the test's number was wrong, not the app. The video screenshot script also compared with 42 s after a drag had
  changed the total; it now compares with the total just before.
- **Honest limits:** the music mix and Show in folder are tried for real only on the PX13 (Windows' video engine and
  Explorer).

**4. How it looks:** `docs/img/video_drag_*.png`, `video_saved_*.png`, `library_answer_*.png`.
```
Drag a part to move it, or drag its edges …   [▮■■■■▮]   [▮■■▮]   [▮■■■■■▮]      0:00 … 3:00
Music: calm.mp3 Remove          Saved: …\Sokhna lift · 37 s · square.mp4 · music: calm.mp3  Show in folder
```

**5. Practice task:** in the plan 12 + 15 + 18 = 45 s, drag part 2's right edge 5 seconds to the left. What is the
new total? (Answer: 40 s.) Then try to drag part 1 over part 2: where does it stop?

**6. New terms.**
- timeline / الخط الزمني
- drag / سحب
- clamp (keep a number between two limits) / حصر الرقم بين حدين
- sound mix / دمج الصوت
- Markdown (simple marks for bold, lists, headings) / تنسيق بسيط بالعلامات
