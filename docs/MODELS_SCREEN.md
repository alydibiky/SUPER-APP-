# Models screen — the agreed design (Ali, 2026-12-03)

Mock-up: https://claude.ai/artifact/4JFzt1K13peqzEH2RdyXrQ (`mockups/models_screen_auto.html`). Picks: `MOCKUPS.md`.

## Behaviour (U1–U5 approved)
- **U1 Automatic by default:** the app picks the right model for every task. **Plus** (Ali's note) "Use a model yourself": a picker that fixes one model for the current chat; "Automatic" brings it back.
- **U2:** the app loads and unloads models by itself; code checks every time that the set fits in memory (96 GB setting).
- **U3:** the screen is mainly for watching, in plain words: memory bar, "Right now …", "Next …", the team by job (Brain, Search, Egyptian Arabic, Photos + second opinion, Coding) with a status each.
- **U4:** downloads always ask first (size + licence), resume after a dropped connection, and are checked (SHA-256) before use.
- **U5:** manual load/unload/other sizes are under "Advanced", folded by default.
- **U6 (not ticked yet, kept):** every decision is written in "What happened" with its reason.

## Look
N5 "Nile · your mix" (`docs/MAIN_SCREEN.md`), Arabic + English, light + dark.
