# Archived: the second phone screen example (PhoneApp)

**What:** a phone UI built by the other session in parallel (`PhoneApp.tsx`, `phoneMode.ts`, its test and a screenshot script).
**Why archived (2026-12-08):** two sessions built the phone app at the same time. We kept ONE phone UI (`app/desktop/src/MobileApp.tsx`) and took its good ideas into it: the 4 home tiles and the "waiting to send" list. Nothing was lost; the rest lives here.
**Bring it back:** move the files back to `app/desktop/src/` (and `tests/`, `scripts/`), and in `main.tsx` show `<PhoneApp/>` instead of `<MobileApp/>`.
Lesson 90 in `docs/LESSONS.md` explains the unification.
