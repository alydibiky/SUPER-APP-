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
