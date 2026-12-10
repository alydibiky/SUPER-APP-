# Archived: the first Skills screen (one list, Upload / Create with AI buttons)

**Why archived (2026-12-09):** Ali picked the new Skills screen (SL3 grouped cards, SP2 skill page with
tabs, SA4 "+ Add skill" menu with a check card). Everything this screen could do is still there:
upload (now "From a file…" with a check card first), switch on/off, show the instructions (File tab),
download for Claude (Export for Claude), remove (asks first, to the skills trash), create with AI.

| File | Was at |
|------|--------|
| `SkillsScreen.tsx` | `app/desktop/src/SkillsScreen.tsx` (commit before `helper/skills-screen`) |

**To bring it back with one prompt:** "Bring back the simple Skills list from `archive/skills-screen-v1/`."
Its texts (`skills.upload`, `skills.create`, `skills.mine`, `skills.builtIn`, `skills.show`, `skills.hide`,
`skills.download`) are still in `i18n.ts`.
