# Super App — Experience Principles (added 29 Nov 2026)
*Copied from the claude.ai project doc `claude/Super_App_Experience_Principles.md`. If the two differ, the project copy wins.*

*Ali's requirement: all the "dirty work" happens behind the scenes. What he sees is a clean, easy, very smart app that installs in one go and connects to his phone with one button.*

## 0. Everything inside the app (Ali, 3 Dec 2026)
Ali doesn't want to use any external apps. Every feature lives in the Super App: models, downloads, PDF reading and notes, files, settings. The only exceptions are one-time system settings that no app can change (for example the MyASUS graphics-memory setting). For those, the app shows the steps itself and checks afterwards that the setting worked.

## 0b. The AI does the work, code checks (Ali, 5 Dec 2026: "I want the AI to do most things, not everything is code")
- The model understands the request, plans, picks tools and skills, and writes the answer and files, the way Claude works.
- Code is the checker and the guard: exact numbers, dates and money are re-checked; files, deletes, secrets and the code box stay safe. A mismatch goes back to the model to fix before Ali sees it.

## 1. Install in one go
- **One installer file** (Tauri .exe/.msi). No separate installs of LM Studio, Python, drivers and so on.
- **First-run wizard, 3 short screens:** language (Arabic/English) → what he uses it for (work, study, Attune…) → "Get ready".
- **Automatic model choice:** the app detects the hardware (RAM, GPU memory) and picks the right models. It downloads them in the background with a progress bar that resumes if the internet cuts.
- **Ready fast:** chat works as soon as the first small model finishes; bigger models arrive quietly later.

## 2. Hidden engine (behind the scenes)
- **Background service:** the AI engine (llama.cpp / LM Studio server) runs silently. It starts with Windows, loads and unloads models automatically, and keeps the right ones in memory.
- **Auto-router:** picks the model + skill + module for each request. He never chooses models unless he opens Advanced.
- **Self-repair:** if the engine crashes, it restarts and tells him in one line.
- **Automatic backups** of models, settings and data to the external SSD / PC HDD.
- **Updates:** an update-watcher checks reviews first, and updates install only after his one-tap approval.
- Battery-smart mode and night-shift jobs run automatically.

## 3. Phone connection with one button
- **Pairing:** a "Connect phone" button shows a QR code → he scans it with the phone app → paired and encrypted.
- **Anywhere:** works at home over Wi-Fi and away from home through a built-in secure tunnel (Tailscale-style), with zero network setup by him.
- **Control:** only his paired devices can connect, and he can remove a device with one tap.
- **Phone app:** same look as Attune, with chat, voice notes, photos and files. Requests queue offline and run when the laptop is reachable.

## 4. Clean, smart interface
- **One main chat + a command bar** (shortcut). He just asks; the app decides how to do it.
- **Simple sidebar** showing only the modules he uses. Everything technical is hidden under "Advanced".
- **Smart defaults** everywhere: suggestions instead of settings.
- **Look:** Arabic/English with RTL, in the same visual style as Attune.
- **"What happened" log:** a simple activity log so he can see what ran in the background.
- **Safety stays visible on purpose:** it still asks before risky actions (delete, send, pay, install).

## 5. Honest trade-offs
- Hiding complexity takes more building time. The installer, wizard, background service and phone pairing should be built early (Phase 0–1), which adds roughly 1–2 weeks to the estimates.
- Some first-time steps can't be fully hidden (Windows security prompts, phone permissions), but they happen only once.

## 6. Saved ideas (not scheduled yet)

### Sign documents module — idea from SignuDoc (saved 30 Nov 2026)
- **Source:** SignuDoc by Kevin Rose (repo NYLLON-SOFTWARE/SignuDoc on GitHub).
  - Free, open-source DocuSign alternative.
  - **MIT licence (commercial-safe).**
  - TypeScript/Next.js + Postgres, deployed to the user's own Vercel account.
  - Its own docs say DocuSign does more; SignuDoc does the everyday signing loop well.
- **Borrow the ideas, not the whole app.** It's a server app, and the Super App runs locally on the PX13. The ideas:
  - Draw your signature once and place it on any PDF (PC and phone).
  - Tamper-evident seal: store a hash (fingerprint) of the signed file, and warn "changed after signing" if anything differs.
  - Signing history / audit trail kept with the document.
  - Later: send a document to someone else to sign, through the built-in tunnel or a self-hosted SignuDoc.
- **Legal note:** in Egypt, fully binding e-signatures go through licensed providers. A drawn signature suits everyday agreements, not big contracts. Verify before relying on it.
- **Money idea:** set up self-hosted SignuDoc for small Egyptian companies (contractors, equipment rental) under their own accounts and logo — a paid setup + monthly support.
- **Before building:** mock-ups for Ali's pick; check the latest SignuDoc version and licence again.

### Interior-design app — Ali's personal design studio (saved 1 Dec 2026)
*For Ali's PERSONAL use, to do his own interior/architecture design work (not a product to sell for now). All parts below belong together in one app. Before building: mock-ups for Ali's pick; search GitHub for open-source projects first.*

#### A. Kitchen builder
- **Inspiration:** a free Arabic "Kitchen Builder" script for 3ds Max. You choose units, edit sizes live, and export a cutting list (CSV) plus PDF plans, elevations and sections with real measurements.
- **Our version, no 3ds Max needed:**
  - **Design mode:** a fast live 3D view (e.g. three.js) on phone and computer.
  - **Parametric units:** each cabinet = rules + numbers. Change any width, height, depth, shelf or drawer and every board recalculates.
  - **Cutting list by CODE, not AI.** It must be 100% exact, because real wood is cut from it. Exports Excel/CSV + PDF drawings.
  - **"Render" button:** photo-realistic images on the PX13 with Blender and/or a local image model that keeps the exact layout and sizes.
  - **AI designer on top:** "L-shaped kitchen 3.2 × 2.4 m with an island" → a suggested layout he adjusts.

#### B. Photo → place items with measurements
- **Flow:**
  1. A photo of an area + 1–2 real measurements.
  2. A depth model works out the scale and perspective.
  3. An item photo + its size, or 2–3 suggestions that fit.
  4. A preview with the measurements drawn on it.
  5. His OK → the item is placed with the correct size, perspective, light and shadow.
  6. Undo / edit ("move it 30 cm left").
- **"Nothing else changes", guaranteed by code:** masked editing, plus an automatic pixel comparison of everything outside the mask. Any change there → the result is rejected.
- **Limits:** photo measurements are a few % off. Confirm with a tape before ordering or cutting.

#### C. Photo / video → editable 3D room
- **Inputs:** a walk-around video + close-ups of each wall + 2–3 tape or laser measurements.
- **Detects:** sockets, switches, AC units, wall edges, columns, beams, doors and windows. Accurate to about 1–3 cm if filmed clearly.
- **Outputs:** a plan (مسقط) + wall elevations (واجهات).
- **Rule:** good for design; check critical sizes with a tape or laser before building.

#### D. House drawings → editable 3D model of the whole house
- **Inputs, best first:**
  1. DWG/DXF (exact).
  2. A PDF exported from CAD.
  3. A scanned plan (needs confirmations).
- **Code checks:** written dimension vs drawn length; rooms close; walls add up to the totals.
- **Unclear → question, never a guess.**

#### E. Design logic assistant ("the smart designer")
- **Layer 1 — rules by code (exact):** clearances, reach, door swings, the kitchen work triangle, stairs.
- **Layer 2 — library (RAG):** his design books, searched with citations.
- **Layer 3 — AI reasoning on context:** users, daily routine, Egyptian climate, privacy, budget.
- **Output:** "⚠️ problem + why + 2–3 better options with a preview". Applied only on his OK, with undo always.
- **Rules table:** the key numbers come from the books; Ali approves them as the architect.

#### F. The design library — books
- **The core three:** Neufert *Architects' Data*, Panero & Zelnik *Human Dimension and Interior Space*, and Alexander *A Pattern Language*. Together they cover about 80% of the "smart designer" logic.
- **More:**
  - *Time-Saver Standards for Interior Design and Space Planning*
  - Ching, *Interior Design Illustrated* and *Architecture: Form, Space, and Order*
  - NKBA *Kitchen & Bath Planning Guidelines*
  - Brown & DeKay, *Sun, Wind & Light*
  - Hassan Fathy, *Architecture for the Poor*
  - The Egyptian Building Code (الكود المصري)
  - 2010 ADA Standards

#### G. Guided design workflow (12 steps, with client-approval gates)
1. Brief (الطلب)
2. Existing drawings (الرسومات الموجودة)
3. Site survey (الرفع المساحي)
4. Client interview (مقابلة العميل)
5. Mood board (المود بورد)
6. Concepts (الفكرة) — gate ✅
7. Space planning & 3D (التوزيع والتصميم)
8. Materials & lighting (الخامات والإضاءة) — gate ✅
9. Technical drawings (الرسومات التنفيذية)
10. Quantities & cost (الحصر والتكلفة)
11. Execution follow-up (متابعة التنفيذ)
12. Handover (التسليم)
