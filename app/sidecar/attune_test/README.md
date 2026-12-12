# Attune auto-tester probe (helper Task 34)

A test written in plain words → taps on an Android phone or emulator → a report with screenshots, pass/fail and
where the screen differed. **No Attune code**: tested on `sample_app.py`, a tiny made-up Budgets + Tasks app that answers
in the same screen format Android's `uiautomator dump` writes.

- `probe.py` — the script reader, the runner, the report, and `AdbDevice` (the real phone, through `adb`).
- `sample_app.py` — the made-up app (with planted bugs for the tests).
- `test_probe.py` — tests (2,500 generated cases every run; `PROBE_N=10000 PROBE_SEED=...` for full runs).
- `example_script.txt` + `example_report.md` — an example and the report it gives on the sample app with a planted bug.

Driver: Android's own `adb` (AOSP source, Apache-2.0). Ready-made Windows download pinned: `platform-tools_r37.0.3-win.zip`,
8,188,601 bytes, SHA-256 `89d108360a3bf2924d3bea837239edaccc22fd6ff5befd3787c4348a9fe4f09d`. That download is under
Google's Android SDK licence, so the app downloads it from Google on Ali's OK and does not ship it.

On the PX13: `python probe.py run example_script.txt --out report --serial <phone id> --package <app>/<activity>`.
