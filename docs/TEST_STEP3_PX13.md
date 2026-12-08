# Test on the PX13 — step 3 (first Windows build)

**Download:** https://github.com/alydibiky/SUPER-APP-/actions/runs/47168429218. Scroll down to **Artifacts** → **SuperApp-Windows-installer** (a zip, sign in to GitHub). Inside: `Super App_0.1.0_x64-setup.exe` (20.8 MB).

**Safety first:** this is a test build. It is not signed yet, so Windows shows "Windows protected your PC". Install only if you're OK with that: press **More info → Run anyway**. It installs only the app (no drivers, no system changes). It can be removed any time from Settings → Apps.

| # | Do this | You should see | ✓ / ✗ |
|---|---|---|---|
| 1 | Run the installer, press Yes in the Windows box | "Super App" in the Start menu | |
| 2 | Open Super App | Window in the Nile look; after a few seconds **Engine ready** (teal) | |
| 3 | Look at the status bar | "Engine ready · 0 GB of 96 GB · No models loaded" | |
| 4 | Press **عربي** on the rail, then the theme button | Everything right-to-left in Arabic; light / dark / Windows | |
| 5 | Close the window, open Task Manager → Details | no `llama-server.exe` left | |
| 6 | Restart the laptop and log in | no window pops up; Task Manager shows `superapp-desktop.exe` and `llama-server.exe` running quietly | |
| 7 | Open Super App from the Start menu | the window appears at once, **Engine ready** | |
| 8 | With the app open: Task Manager → end `superapp-desktop.exe` | `llama-server.exe` disappears too | |

Not in this test yet: models, speed and the 96 GB setting. They need the Models screen (download inside the app), which comes next with mock-ups.

Send screenshots of anything that looks wrong.
