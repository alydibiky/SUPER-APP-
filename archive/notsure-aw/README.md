# Archived: "not sure" A + W (2026-12-08)

Ali OK'd A + W (NS-U1–U6) on the main session's page, and it was built (commit d0dbcb6, Lesson 86). Later the
same day he OK'd **N-E** on the helper's page (U1–U8), which was built and replaced it (Lesson 85).

What A + W did: the whole coral line stays (A's rule), and inside it at most 2 words under a 75 % chance get a
stronger coral mark. Held-out (FLEURS ar_eg test 428): 138/153 = 90.2 % of wrong coral lines had a mark on the
real mistake; 56.6 % of marks were on wrong words.

To bring it back: `git apply archive/notsure-aw/aw.patch` on the commit before N-E, or ask Claude:
"bring back the A + W not-sure marks from archive/notsure-aw". Files: `aw.patch` (the whole code change),
`sure_words.py` (its measurement), `test_doubt_aw.py` (its 10,000-case test).
