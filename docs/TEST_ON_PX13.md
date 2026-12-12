# How to test the Super App on your PX13 (2026-12-12)

Do it in this order. Each part says **what to do** and **what you should see**. If something looks wrong, take a
screenshot (Win + Shift + S) and send it with the step number, e.g. "C3: the total said 41 s".

## A. Get the newest installer and install it (10 minutes)

1. On the PX13, open the newest **green** Windows build: https://github.com/alydibiky/SUPER-APP-/actions (a green ✓
   next to "Windows build"; the newest one is at the top). Sign in to GitHub if it asks.
2. Scroll to the bottom → **Artifacts** → **SuperApp-Windows-installer**. A zip downloads (about 70 MB).
3. Right-click the zip → **Extract All** → open the folder → double-click `Super App_…_x64-setup.exe`.
4. Windows says "Windows protected your PC" (the app isn't signed yet). Press **More info → Run anyway**. It installs
   only the app: no drivers and no system changes. You can remove it any time from Settings → Apps.
5. **Before you install over an older copy:** the app backs up your data at 09:15 every day and before every update.
   To be extra safe, first open the old app → **What happened → Backups → Back up now**.

## B. First start and models (30–90 minutes, mostly waiting for downloads)

| # | Do this | You should see |
|---|---|---|
| B1 | Open Super App from the Start menu | The setup wizard: the laptop check shows your memory, graphics and free disk |
| B2 | If the wizard says the graphics memory is low, follow its MyASUS steps (inside the wizard) and press **Check again** | The memory line turns ✓ |
| B3 | Press Next → it shows the models with their **sizes and licences** → press **Download** | Downloads with %, time left, Pause / Continue. Nothing downloads before you press |
| B4 | When a model arrives | The status bar says **Engine ready** and the model's name |
| B5 | Write me the numbers from **Settings → Models → Advanced**: GPU memory, which models are loaded | (I need these for the 96 GB memory test) |

## C. Every-day features (try each, 2–5 minutes each)

| # | Area | Do this | You should see |
|---|---|---|---|
| C1 | Chat | Ask in Egyptian Arabic: "إيه أحسن ونش لرفع ٤٠ طن على ١٢ متر؟" | The answer streams word by word; a line says which model answered and how fast the first word came |
| C2 | Router speed | Ask an English question, then an Arabic one | "🔀 … loaded in X s". **Send me X** (the goal is ≤ 10 s) |
| C3 | Maths / money | "6 days × 18,500 + 14 % VAT" | 126,540, with ✓ "checked by code" |
| C4 | Files | "Make an Excel invoice for Sokhna Port, 6 days at 18,500 with VAT" | A file card → **Open** opens it in Excel; the formulas work |
| C5 | Library | Libraries → add a crane manual PDF → ask a question about it | The answer has 📖 chips; a chip opens the real page with the sentence in gold; bold and lists look like chat answers (new today) |
| C6 | Excel folder | Settings → Connections → choose your OneDrive Excel folder → ask "what's the total of …" | The answer says file › sheet › cell, with a way to open it |
| C7 | Memory | Say "remember the LTM 1100 day rate is 18,500" → open **Memory** | It's saved; you can edit it or delete it (deleted items go to the trash, with Undo) |
| C8 | Strength tests | Side bar → **Strength tests → Run** (takes a while) | Real scores per area. **Send me a screenshot** |

## D. The assistant that works for you (Claude Duet-like)

| # | Do this | You should see |
|---|---|---|
| D1 | Settings → **Sites → Add** your supplier portal (or your ERP) → **Open** → sign in once yourself | The site opens inside the app; the next time you're still signed in |
| D2 | Settings → Sites → set a daily time (e.g. 09:00) | At that time, **Needs you** tells you only what changed |
| D3 | Automations → **Your tasks → New**: "Every working day 09:00: read the supplier portal's new orders" → **Run now** | The run appears under Active, then Resolved; anything that would send or submit waits under **Waiting on you** with **Allow once** |
| D4 | Connect Gmail (Settings → Connections, follow the guide in the app) | Needs you gets the AI's prepared **draft** replies; nothing is sent until you press |
| D5 | Wait for a Windows notification from Needs you | A Windows pop-up; clicking it opens the app |

## E. The newest parts (built 2026-12-12; never tried on real Windows yet)

| # | Area | Do this | You should see |
|---|---|---|---|
| E1 | Video | Side bar → **Video → Choose a video** (a phone video of a lift) → "make a 45-second Reels post with Arabic subtitles" → **Make the plan** | A table of parts whose seconds add up to the total |
| E2 | Video timeline | **Open the timeline** → drag a gold part, and drag its edges | It moves; the total changes; it never goes over the next part |
| E3 | Video music | **Choose a sound file** (an mp3) → **Make it** | Saved in Documents › Super App › Videos; **Show in folder** opens Explorer on it; the music plays quietly under the voices |
| E4 | PC control | Ask "open Notepad and type hello" | A plan → your OK → it types; **Stop** works three ways (Stop window, Ctrl+Alt+Backspace, mouse to the top-left corner); pressing Enter asks first |
| E5 | Attune tests | Phone plugged in with USB debugging on → side bar → **Attune tests** → "check adding 250 to the budget" | It asks before downloading adb (8 MB); the steps tick on the phone; a send/pay/delete step asks first |
| E6 | Changes to the app | Side bar → **Changes to the app** | It asks for the app's source folder first; leave this one for last (the build takes 20–40 min and about 15 GB) |
| E7 | Phone | Settings → **Phone link** → scan the QR with the phone app | The 4 emojis match on both; chats from the phone are answered by the laptop |

## F. What to send me

1. Screenshots of anything wrong (with the step number).
2. The numbers from **B5, C2 and C8**.
3. For **E1–E3**: did the new video play, and did the subtitles match the voice?
4. Your picks on the ERP page: https://claude.ai/artifact/Er7MSi6UjLuEHvPzCJAgc9

Never uninstall or delete the app's data to "fix" something. Send me a screenshot first; your data is in the daily
backups.
