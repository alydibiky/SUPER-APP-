# Main screen — the agreed design (Ali's OK, 2026-12-03)

Build exactly this. Clickable prototype: https://claude.ai/artifact/Jq24oavkUXVSojJ7mSDxkq (`mockups/workspace_k2_combined.html`). History of options and picks: `MOCKUPS.md`.

## Layout (K2)
- **Rail** (far side, thin):
  - **All** — every project at once: needs you / working / done, today's counts, recent files.
  - **Chat** — a plain chat like Claude: one centred column, its own history, no project needed. The **Organizer** chat is pinned at the top.
  - **✧ Assistants** — helpers like Gemini's Gems, with voice and follow-ups. "Assistants" is a working name; Ali picks the final one.
  - Then one icon per project (Adrighem, Attune, Study, Life, AI), with an amber/orange number when something needs Ali.
- **Sidebar** for the open project: + New session, search (Ctrl + K), **Features** (each with its own icon, colour and screen), **Sessions** with status dots.
- **Main area:** the session (to-do pinned on top, steps folded one per line, Allow / Don't cards) or the feature's own screen.
- **Side panel** with tabs: Preview · Files · Sources (book + page, highlighted lines) · Activity. It slides in and out.
- **Status bar:** engine, memory used of 96 GB, loaded models, context.

## Behaviour
- **Smooth:** everything opens inside the same window with a short slide or fade (about 0.2 s). No pop-up windows. Animations are off when Windows "reduce motion" is on.
- **Order anything from any type box:** "open fleet", "افتح الموديلات" and "take me to the quote" navigate. Other orders (make, move, start, search) are carried out. Delete, send, pay and install always ask first.
  - In the real app, the manager model understands the order and code does the navigation or action. The word matcher in the mock-up is only a demo.
- **Organizer chat:** Ali talks to it to organise and command other chats and sessions: move them into projects, start sessions, rename, summarise what's waiting, open anything. Each action shows as a line with an Open button.
- **Images:** three ways to start one.
  1. Just ask; the manager routes to the image model (swap ≤ ~10 s).
  2. + Tools → Create an image (size, style, 4 results).
  3. `/image`.
  Results appear in the chat; saved ones go to Documents.
- **Assistants:**
  - **Setup:** name, instructions, knowledge files, voice, model team, allowed actions.
  - **Talk:** by voice (speech-to-text, then a spoken reply) or by text.
  - **Follow-ups:**
    - Set by the assistant or by Ali; each has an on/off switch, and they are listed in "Follow-ups today".
    - **Most important (Ali):** a follow-up is a real conversation, not just a notification. Ali answers it right there by voice or text; the assistant checks the answer, replies, continues, and remembers the context.
    - It never acts without asking.
- **Languages and themes:** Arabic (right to left) and English for every line; light and dark.

## Look: "Nile · your mix" (N5 = Ali's N1 + N3 + N4)
- **Light (N4):** white frosted pages, a solid deep-teal side, **gold buttons**, orange for "needs you".
- **Dark (N1):** the whole app dark Nile teal-black, gold buttons, coral for "needs you".
- **Both (N3):** frosted glass over a soft teal-to-gold glow. In the real app, use Windows 11's own Mica/Acrylic effect (Tauri window-vibrancy).
- **Font:** IBM Plex Sans + IBM Plex Sans Arabic (one family, both languages).
- **Project colours:** teal #14837b, gold #d4a23a, coral #e0604f, blue #3b82f6, violet #8b5cf6.
- Ali said earlier rounds were weak. Keep improving polish while building, and show him screenshots of the real app early.
