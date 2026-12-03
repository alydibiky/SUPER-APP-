# Super App — the complete plan (3 Dec 2026)

One document with **everything decided so far** for Ali's Super App: what it is, how it's built, the models, how it gets smarter and learns, the tools, the skills, every module, the phone side, safety, and the build phases.

- **Sources:** Ali's saved plan (26 Nov – 3 Dec 2026 chats), `docs/PRINCIPLES.md`, and the PX13 handoff.
- **Estimates are estimates**, and every model name must be **re-checked at build time** (new models come out every month).
- **Where it lives:** the claude.ai project "Asus Px 13 Laptop And PC Setup" (`claude/SUPER_APP_FULL_PLAN.md`) and the private repo **alydibiky/SUPER-APP-** (`docs/FULL_PLAN.md`).

---

## 1. What the Super App is
- **One all-in-one desktop app on the PX13** (Ryzen AI Max+ 395, 128 GB) that runs **local AI offline**. Ali uses it for work, study, life, design and building his businesses.
- **Built part by part.** Each finished part is used every day while the next one is built.
- **Connected to Attune, never a copy of it.** Attune stays the planner + money app on the phone. The Super App sends things to it (tasks, budgets, receipts) and lends it the laptop's strong models.
- **Order:** **Attune's launch comes first.** The Super App starts after it, or runs slowly in parallel without touching Attune.
- **Ali's core requirement:** *all the dirty work happens behind the scenes.* What he sees is a clean, easy, very smart app that installs in one go and connects to his phone with one button.

## 2. The experience (what it must feel like)
### 2.1 Install in one go
- **One installer** (.exe/.msi). No separate installs of LM Studio, Python or drivers.
- **First-run wizard, 3 screens:** language (Arabic/English) → what it's for (work, study, Attune…) → **Get ready**.
- **Hardware check:** reads RAM and GPU memory, picks the right models, and downloads them in the background with a progress bar that **resumes** if the internet cuts.
- **Usable in minutes:** chat works as soon as the first small model is ready; bigger models arrive quietly later.

### 2.2 Clean, smart interface
- **One main chat does everything.** He types or speaks ("transcribe this chat", "make a quote for a 100-ton crane", "show me late invoices"). The app chooses how.
- **Command bar:** one shortcut from anywhere in Windows (like Raycast / Spotlight).
- **Simple sidebar:** only the modules he uses, grouped **Work 🏗️ · Study 📚 · Life 🏠 · AI ⚙️**.
- **Arabic and English** with proper right-to-left layout. **Same look as Attune.**
- **Smart defaults:** the app picks the model, skill and settings. Everything technical sits under **Advanced**.
- **"What happened" log:** a plain activity log of what ran in the background.
- **Safety stays visible:** it always asks before deleting, sending, paying or installing.

### 2.3 Fast and smooth
- **Stack:** Tauri (light desktop shell) + a local database = instant opening, switching and searching.
- **Speed tricks:** modules load only when opened; heavy jobs (transcribing, indexing books, converting) run in the background with progress, so the app never freezes.
- **Live answers:** answers stream word by word. Prompt caching and keeping models loaded make the first word appear fast.
- **Ali's speed rule:** **accuracy first**, as long as the model writes at least ~2× human reading speed (~15 tokens/s).

---

## 3. How it's built (architecture)
| Part | Choice | Why |
|---|---|---|
| Desktop shell | **Tauri** (Rust inside; Ali never touches it) | Small, fast, a real Windows app |
| Interface | **React + TypeScript** | Same tech as Attune → same look, reusable designs |
| AI tools | **Python** helper (sidecar) | Home of almost every AI tool: transcription, OCR, conversion, libraries |
| AI engine | **llama.cpp server / LM Studio server** as a silent background service | Runs the local models; the app talks to it like a cloud API |
| Data | **SQLite** + files on the SSD | Local, private, fast |
| Features | **Plug-in module system** | Add a module without breaking the others |
| Connections | **MCP** + a **skills folder** | Plug in GitHub, Supabase, Vercel, Gmail, Calendar, Drive, Playwright… |
| Phone link | QR pairing + encrypted **Tailscale-style tunnel** | Works at home and away, with zero network setup |

**Not PHP:** PHP is made for websites on servers, and its AI tooling is weak. It fits a website like DLift, not this app.

### 3.1 The hidden engine (behind the scenes)
- **Starts with Windows**, loads and unloads models automatically, and keeps the right ones in memory.
- **Self-repair:** if the engine crashes, it restarts itself and says so in one line.
- **Automatic backups** of models, settings and data to the PC's 2 TB HDD or an external SSD.
- **Update-watcher:** checks reviews of each Windows / AMD driver / BIOS / MyASUS / LM Studio update and says *install* or *wait*. Nothing installs without Ali's one tap.

### 3.2 Battery-smart and night shift
- **On battery:** only light background jobs (Gmail, sync, scout, reminders); heavy jobs pause and resume when plugged in.
- **Low battery:** switches to the smaller, efficient model.
- **Night shift:** big jobs (books, long transcriptions, batch conversions, tests) run at night while plugged in, with a **morning report**.
- **Laptop care:** mostly plugged in with Battery Care ~80%; use the original 200 W charger for heavy AI; chip 70–90 °C under load is normal, ~95–100 °C means improve airflow; HWiNFO to watch temperatures.

---

## 4. The models
### 4.1 The model team (re-check before building; this was the Nov 2026 plan)
| Role | Candidate | Notes |
|---|---|---|
| **Thinker** (hard questions, plans) | Qwen3.5-122B-A10B (~70 GB, Apache 2.0) | Strongest safe pick then; compare with newer ones, e.g. Ling-3.2-air (124B / 5.5B active) |
| **Egyptian Arabic** | Jais-3-MoVA-36B-A4B (Egyptian + MSA, Apache 2.0, text only) | For Arabic writing and replies |
| **Fast general + vision** | Qwen3.6-35B-A3B with MTP (~20 GB Q4) | Everyday tasks and photos |
| **Tiny guesser** | Qwen 0.8B–2B | Speculative decoding only |
| **Watch** | Smaller Qwen4 open models, Qwen3.8-Flash-Next (too big at Q4 for 96 GB; licence may need a separate deal for assistant use), **loop transformers** (reuse layers for deeper thinking in the same memory) | Model scout tracks these |

- **Precision rule:** higher-precision quants for hard questions, Q4 for long or easy tasks. *Plan with higher precision, implement with faster/lighter.* Faster models do background and agent jobs.
- **Engine tips:** LM Studio / llama.cpp over Ollama. Never `--no-mmap`. Native MXFP4 for gpt-oss-120b. Full GPU offload + flash attention.
- **GPU memory:** MyASUS → "Memory Allocated to Integrated GPU". Test with LM Studio before changing (target ~96 GB for big models).

### 4.2 Auto-router
- **Choice:** picks the **model + skill + module** for each request (fast model for easy things, thinker for hard ones). Ali never chooses unless he opens Advanced.
- **Claude fallback:** optional, and only with Ali's approval (see §5.1 #8).

### 4.3 Speed: lossless by default
- **Default = faster without changing a single word:**
  - Speculative decoding / built-in multi-token prediction where the model supports it.
  - Prompt and KV-cache reuse.
  - Keeping models loaded.
  - The correct GPU setup.
- **Optional "Turbo" = thinker + writer:** the strong model writes short notes, the fast model writes the long text, and a check confirms numbers and names match. Only for long outputs, only when Ali turns it on.

### 4.4 Owning the models
- **They keep working forever:** downloaded models work offline for good. It's a licence, not ownership.
  - Apache 2.0 is perpetual; custom licences, e.g. the Qwen Community License, have conditions. Check them before using a model in Attune.
- **Back up every model** with a note: name, version, quant, download date and the licence file.
- **Keep spares:** a working LM Studio installer and a copy of llama.cpp.
- **If llama.cpp ever stops,** the same models run in koboldcpp, Ollama, ik_llama.cpp, Jan or GPT4All (GGUF), or in transformers / vLLM / SGLang (original weights).

### 4.5 How strong will it be (estimate, Dec 2026)
- **Today:** on the AA Progress Index, Opus 5.5 ≈ 354; the best laptop-size model ≈ 307.
- **Estimate:** laptop-size models reach about **Opus 5.5 level in ~7–11 months** (around summer 2027).
- **Meanwhile:** the tools in §5 close much of the gap, and hard items go to Claude for **review** (far cheaper than having Claude build everything).

---

## 5. The intelligence core
### 5.1 The 10 strengtheners (start with 1, 2, 3 + skills)
1. **Tools instead of guessing:** calculator, Excel reader, code runner. **Code decides exact things** (money, measurements, dates, cutting lists).
2. **Long-term memory** of his prices, companies, clients and preferences.
3. **Learning from his corrections** (saved examples; see §6).
4. **Self-check** before answering.
5. **Second opinion:** two models compare important answers.
6. **Planner + worker:** the big model plans, the fast one executes.
7. **Test-and-fix loop** for code: write → run tests → fix → repeat.
8. **Smart escalation to Claude** when it's unsure or the task is too hard — **only with his approval**.
9. **Library search with citations:** book + page.
10. **Later:** fine-tuning on his own data.

### 5.2 Skills system
- **Skill = a short, focused instruction file** for one kind of job. Examples:
  - crane quotation
  - RFQ analysis
  - Arabic book extraction
  - Attune support replies
  - per-document skills (quote, invoice, letter…)
- **Claude writes the first skills** from his real work; the app **auto-picks** the right one.
- **"Add skill" button** for his own.
- **Same format as Claude's skills**, so one skill works in both places.

### 5.3 Long jobs and overnight work
- **Big projects are split into small checked steps,** each with a log and tests, so the model doesn't lose focus or track.
- **Morning report:** what was done, what failed, and what needs him.
- **Claude review:** for important results, the app prepares a compact package for Claude to review and fix.

---

## 6. How the app learns (gets smarter with use)
| Way it learns | What it does | Who approves |
|---|---|---|
| **Memory** | Remembers his facts: prices, clients, companies, people, preferences, his own design rules | He can view, edit and delete everything |
| **Corrections → examples** | Every time he corrects an answer, the correction is saved as an example and shown to the model next time | Automatic, visible in a list |
| **Approved answers** | Answers he approves (e.g. Attune support replies) become templates the app may reuse automatically **only** for close matches | He approves each template |
| **Skills grow** | New skills from repeated work; Claude improves them; he adds his own | He approves new skills |
| **Rules tables** | Exact rules extracted to tables that code checks (design clearances, pricing rules) | **He approves as the architect / owner** |
| **Asks instead of guessing** | When a request could mean two things, it asks, then remembers the answer | — |
| **Model scout** | Watches for new models that are stronger or better fits for his laptop (incl. Qwen4, loop models) and tells him | He decides to switch |
| **Self-improving app** | He asks in chat to change something → the local model edits the app's own code in a **safe copy** → tests → shows the diff + preview → he approves → **one-tap rollback** (Git backups). Core parts are locked. Small changes now; bigger ones once local models are Opus-level; big changes go to Claude meanwhile | He approves every change |
| **Fine-tuning (later)** | Trains a model on his own approved data | He decides when |

---

## 7. Tools inside the app
- **Exact helpers:** calculator, unit converter, Excel/CSV reader, **code runner**, date and money math (code, not guessing).
- **File creation, offline (Arabic + English):**
  - Word, **Excel with working formulas** (the app tests the formulas after creating), PowerPoint and PDF.
  - Uses **company templates** (logo, colours, fonts) for Adrighem & Aldibiki, Attune and others.
  - Arabic RTL fonts and alignment are tested early.
- **Converters:** documents, images, audio, video, **OCR** (incl. scanned Arabic). Batch commands: "convert this folder".
- **FFmpeg** for video. **Whisper / Jais Speech** for transcription.
- **Web research** with sources (needs internet). Claude reviews important reports.
- **MCP connections:** GitHub, Supabase, Vercel, Playwright, servers over SSH, Gmail, Calendar, Drive.
  - Lets him build, deploy and test sites and apps from one chat.
  - Read-only by default. Asks before deleting data, schema changes or live deploys. Staging first. Database backups. Keys stored encrypted and never shown.
- **PC control:**
  - Commands and scripts first (reliable).
  - Screen-seeing mouse/keyboard control for simple repeated tasks (better with Qwen4-level models).
  - Can also control his **desktop PC** over the home network.
  - Rules: allowed apps and folders only, an **emergency stop key**, an action log, undo/backups, never payments or passwords.

---

## 8. Background agents
- **Update-watcher:** reads reviews of each Windows / AMD / BIOS / MyASUS / LM Studio update → install or wait.
- **Model scout:** new models that fit the laptop better.
- **Personal agent (like Hermes Agent):** always on, remembers him, works in the background, reachable on **Telegram / WhatsApp**.
- **Automation builder (like Zapier / n8n) in plain words.** Example: "When an RFQ email arrives → add it to the board → extract the data → remind me in 2 days."
- **Gmail support for Attune:** reads, sorts, answers **only approved matches** automatically, and drafts the rest. Money, privacy, account and angry users **always go to Ali**; hard issues go to Ali, then Claude. A daily summary.
- **Daily briefs:**
  - Morning brief: tasks, emails, crane bookings, Attune reports.
  - News + **gold / economy explained academically through geopolitical events**, in simple language.
  - Daily Gmail lessons (a language or a chosen topic).
- **Night shift:** batch jobs with a morning report.
- **Folder organizer:** shows the plan first, keeps an undo log, **never deletes**.

---

## 9. Modules (Ali picks the order; each is built with mock-ups first)
### 9.1 Knowledge
- **Library assistant:** ~50 books per library.
  - Indexed once, then questions answered across all books with **book + page citations**.
  - Libraries are kept separate: history, fiqh / Islamic jurisprudence, crane manuals, architecture, design.
  - Uses "each book, then combine" for complete answers. Good OCR for scanned Arabic books.
- **Transcriber:**
  - Record or upload audio and video. Offline Egyptian Arabic / MSA / English, even mixed mid-sentence.
  - Timestamps and speaker labels.
  - On top: summaries, action items, translation, quizzes. Export to Word / PDF / SRT, or into a library.
  - Test **Whisper vs Jais Speech** and keep the better one.
- **Chat processing (WhatsApp / Telegram):**
  - Effortless version: **Syncthing** syncs the phone's WhatsApp Voice Notes folder to the laptop over Wi-Fi.
  - He exports only the chat text and presses **Process chat**.
  - The app matches voice notes by date and order, transcribes, organizes, and flags uncertain matches.
  - Optional daily watching of important chats with running summaries.
- **Feeds the other modules:** meetings → boards, lessons → library, site notes → reports, calls → CRM.
- **Lecture videos:** kept only with the owners' permission. Owners share files by direct link; the app keeps a note of each permission.
- **Audio overview** of documents in Arabic / English (like NotebookLM). Knowledge map (like Obsidian's graph). Read-later with AI summaries. Highlights resurfacing (like Readwise).

### 9.2 PDF and files
- **PDF reader/editor:** large PDFs, pen handwriting, typed Arabic/English, highlights and shapes, signatures, add/delete/reorder/merge pages. Local AI to summarize, translate, explain crane specs, and search.
  - **Notes and saving (Ali, 2026-12-03):** type or write notes on the page or beside it. **Save** them into a folder inside the app or into a library. The notes stay linked to the PDF and page, can be found in search, and can be opened again.
  - Edits are saved as a new version, so the original file is never overwritten without asking.
- **Smart PDF → Word:**
  - Runs several converters (pdf2docx, LibreOffice, Docling) and keeps the best result.
  - A vision model compares the pages and auto-fixes, then reports which pages to check.
  - **Never alters the original.**
- **iLovePDF-style tools offline:** merge, split, compress.
- **Pen handwriting → text.** Photo-to-understanding (like Google Lens). **Smart photo search** by description.

### 9.3 Media
- **Video editing (FFmpeg):** cut and join, silence removal, Arabic/English subtitles, logo / music / text, resize per platform, compress, find moments. CapCut for the creative final touch.
- **Image generation** (MuseTree / local models). Social posts and marketing designs (like Canva).

### 9.4 Work and business (crane company, RFQs, clients)
- Boards (like Trello). Notes / wiki (like Notion). Calendar and scheduling. Time tracker.
- **CRM** for crane clients: history, quotes, follow-up reminders.
- **Invoices and payments tracking.** **Quotes** (crane quotation skill).
- **Inventory / warehouse.** **Crane fleet manager:** each crane's location, bookings, maintenance, documents.
- **Crane booking page** (like Calendly, could connect to DLift).
- **Dashboards:** live charts for the companies, Attune users and finances.
- **Smart email inbox** (like Superhuman). **Site photo organizer** (by crane / project / date).
- ERP / warehouse apps / RFQ work as needed.

### 9.5 Personal and learning
- **Offline voice assistant** in Egyptian Arabic.
- **Idea inbox** and a **private diary / ideas vault** that organizes, links and reminds.
- **Screen helper hotkey:** explain, translate or summarize what's on screen. **Clipboard magic:** translate, rewrite or reply to what you copied.
- **Language tutor** (incl. Turkish practice, Duolingo-style). **Flashcards** with spaced repetition (like Anki). Mind maps. Whiteboard (sketch with the pen; the AI turns it into plans).
- **Receipt scanner → Attune money.**
- **AI food assistant:** suggests options by taste and budget → opens Talabat on the restaurant → **he confirms the order himself**; can draft WhatsApp orders; **never pays automatically**.
- **Project manager agent** across all his projects.
- Optional smart home control (Home Assistant).

### 9.6 Sign documents (idea from SignuDoc, MIT licence)
- **Features:** draw the signature once and place it on any PDF (PC and phone); **tamper seal** (a hash fingerprint warns "changed after signing"); an audit trail.
- **Later:** send a document to others to sign, through the tunnel or a self-hosted SignuDoc.
- **Legal note:** in Egypt, fully binding e-signatures go through licensed providers. A drawn signature is for everyday agreements.
- **Money idea:** self-hosted SignuDoc setups for small Egyptian companies (setup fee + monthly support).

### 9.7 Interior-design studio (Ali's personal design work) — full detail in `docs/PRINCIPLES.md` §6
- **A. Kitchen builder:**
  - Parametric units with a live 3D view (three.js).
  - **Cutting list by code** (100% exact), exported to Excel/CSV + PDF plans.
  - **Render** with Blender or a local image model. An AI layout suggester.
  - Option: AI drives SketchUp/Blender by script.
- **B. Photo → place items:**
  - Photo + 1–2 measurements → depth model → item placed with the right size, perspective and light.
  - Masked editing + a **pixel check outside the mask** guarantees nothing else changes.
- **C. Photo / video → editable 3D room:** walls, sockets, switches, AC, doors and windows (~1–3 cm). Outputs a plan + elevations.
- **D. House drawings → 3D:** DWG/DXF (exact) > CAD-exported PDF > scan. Code checks written vs drawn dimensions. Unclear → a question, never a guess.
- **E. The smart designer:** rules table by code (clearances, reach, door swings, the kitchen triangle) + the book library (RAG) + reasoning on users, routine, Egyptian climate and budget. Outputs "⚠️ problem + why + 2–3 better options". Applied only on his OK.
- **F. Book library:** Neufert, *Human Dimension & Interior Space*, *A Pattern Language* (≈80% of the logic), plus Time-Saver Standards, Ching, NKBA, *Sun Wind & Light*, Hassan Fathy, the Egyptian Building Code, and ADA 2010. Legal copies only.
- **G. Guided 12-step workflow:** brief → drawings → site survey → client interview → mood board → concepts ✅ → planning & 3D → materials & lighting ✅ → technical drawings → quantities & cost → execution follow-up → handover.
- **Rule:** photo measurements are a few % off — confirm with a tape or laser before ordering or cutting.

---

## 10. Phone side
- **"Connect phone" button** → QR code → scan → paired and **encrypted**. Only his paired devices can connect, and he can remove one with a tap.
- **Mobile remote mode:** the laptop stays plugged in at home or the office as the server, and the phone uses it from crane sites over a **Tailscale-style tunnel**. Works the same at home on Wi-Fi.
- **Phone app** (same look as Attune): chat, **voice notes**, **site photos**, files, making documents.
- **Offline queue:** requests wait while offline and run when the laptop is reachable.
- **Attune link:**
  - Sync planner tasks, budgets, skills and libraries.
  - **Attune's agents use the laptop's strong models.**
  - For public Attune users, the same feature connects each user to **their own** computer, never Ali's.
- **Cross-device copy/paste:** Windows clipboard sync (laptop ↔ PC), **KDE Connect** (Honor phone ↔ computers), Syncthing for folders. Possibly a built-in shared clipboard later.
- **Today's desk:** PowerToys Mouse Without Borders (PC ↔ laptop), already working.

## 11. Attune ↔ Super App (summary)
| Super App does | For Attune |
|---|---|
| Strong local models over Wi-Fi / tunnel | Attune's agents get smarter |
| **Auto-tests Attune** (emulator or his phone by USB: scripted taps + screenshots → bug report he brings to Claude) | Fewer bugs before release |
| Gmail support agent (approved answers only) | Faster replies to users |
| Receipts, budgets, tasks → Attune | One source of truth for money and planning |
| A separate design app in the Attune family (e.g. "Attune Space") | Furniture budget → Attune money, tasks → the planner |

---

## 12. Safety and privacy (built into everything)
- **Local first:** everything stays on the laptop unless he chooses web research, MCP services or Claude.
- **Always asks first** before: delete, send, pay, install, live deploys, schema changes, and system or security settings.
- **Never:** payments, passwords, OTPs. Keys are stored encrypted and never shown.
- **Least privilege:** allowed apps and folders only; read-only by default; an emergency stop key.
- **Undo everywhere:** action log, backups, Git rollback for the self-improving code, plan-first file moves, never deleting originals.
- **Licences:** every borrowed project or model must be commercial-safe (MIT / Apache-2.0 / BSD); the source is noted.
- **Teach security as we build:** each layer is explained when it's added — login, permissions, secret keys, encryption, input checking, rate limiting, updates, backups, logs, least privilege.

---

## 13. Build phases (estimates, part-time, with testing on his laptop)
| Phase | What he gets | Estimate |
|---|---|---|
| **0. Foundations** | PX13 fully set up; fresh model research; GitHub search for starting points; stack confirmed; main-screen mock-ups → his pick | ~1 week |
| **1. Core** ⭐ | Hidden engine service + installer/wizard; chat + command bar; **router**; **skills**; **memory**; **tools**; **learning from corrections**; Word/Excel/PDF/PowerPoint creation; activity log; backups | ~4–6 weeks → **usable app** |
| **2. Knowledge** | Libraries with citations; transcriber + chat processing; PDF app; converters; smart PDF → Word | ~4–6 weeks |
| **3. Phone + Attune link** | QR pairing + tunnel; phone app; Attune agents on the laptop; Gmail support; Attune auto-testing | ~4–6 weeks |
| **4. Business** | Boards, CRM, fleet manager, invoices, quotes, dashboards | ~6–10 weeks |
| **5. Power** | MCP (GitHub, Supabase, Vercel…), PC control, personal agent, automation builder, **self-improving app** | ~6–8 weeks |
| **6. Extras (ongoing)** | Interior-design studio, sign documents, video editing, tutor/flashcards, food assistant, everything else he picks | One module at a time |

- **About 1–1.5 months:** a useful app.
- **About 3–4 months:** most daily needs.
- **About 6–9 months:** the full Super App, which then keeps growing.

## 14. How we work while building (rules)
- **Mock-ups first:** any visible change gets 3–4 mock-ups → his pick → build.
- **Search GitHub first:** compare open-source projects with commercial-safe licences, and note the source.
- **Code for exact things,** model for fuzzy things.
- **Test every feature:** a generator of many varied, hard cases, reported honestly.
- **Teach while building:** one lesson per feature in `docs/LESSONS.md` and the "Learn While Building: Code & Security Guide". Each lesson has an analogy, ≤15 lines of code, the safety part, and a practice task. Terms in English + Egyptian Arabic.
- **Small, targeted changes;** never commit secrets.

## 15. Open decisions for Ali
1. **Which modules come first** after the core (his daily needs).
2. **The main-screen look** (from the Phase 0 mock-ups).
3. **The final model team**, after fresh research on the PX13 (and the GPU memory split).
4. **The app's name and icon.**
5. **The design studio:** our own 3D engine vs AI driving SketchUp/Blender.
6. **When to start**, relative to Attune's launch.
