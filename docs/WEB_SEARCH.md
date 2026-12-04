# Web search — approved design (Ali's OK, 2026-12-04)

Build exactly this. Mock-up: https://claude.ai/artifact/TcUiNiqmx2jwfGLLxn2VST (`mockups/web_search_combined.html`). Picks: W1; W2 (to be togglable in the settings); W3. U1–U7 ✓, OK ✓.

- **U1** Code checks every question for "needs the internet" (today's prices and rates, news, weather, results, links, "latest", "دوّر على النت") and says why. Sums, dates, his files and explanations never need it. → `app/engine/src/web.rs` `needs_web` (built, tested).
- **U2** Setting "Search the web by myself" / "دوّر على النت لوحدك" in Settings → Internet. **Starts Off.**
- **U3** Off: asks every time, shows the exact words to send, offers "Answer without internet" (screen A).
- **U4** On: searches by itself with a visible line (what it searched for) and Stop (screen B).
- **U5** Private things (client names, amounts, phone numbers, emails, IDs, words from his files or chats) always ask first, even when On, and offer a search without them (screen C). → `private_parts` / `without_private` (built, tested).
- **U6** Every web answer names its sources with a link and the time each page was opened; every search is listed in Activity.
- **U7** No internet: say so and answer from the laptop, marked "may be old".

**Service and privacy: P1, picked by Ali on 2026-12-04.** He said: "they don't see or have access to my data but they can see what I searched for… more accurate and fast".
- Brave Search API, from the normal connection (no Tor), so it's fastest and reaches the most sites.
- What leaves the laptop: **only the search words** (private parts are taken out first, and U5 asks), plus Ali's own key. No chat, no files, no cookies, no name.
- Pages opened for the answer: plain text only, at most 2 MB and 8 s each, 3 pages, a generic browser name.
- The key is created and paid for by Ali himself on Brave's site; the app keeps it only on the laptop, never in logs or in git.
- Code: `app/engine/src/websearch.rs`; tests: `app/engine/tests/websearch.rs` (10k pages, 10k answers, 10k search words, held-out, 2.5k).

## Ali's OK, 2026-12-04: smart free search (S1–S8) — replaces P1 (Brave)

Ali: "S1; S2; S3; S4; S5; S6; S7; S8 (But I want them strong as possible in searching with deep researching also, and try to make it close to Gemini level in web search); OK".

| # | What | Where in code |
|---|------|---------------|
| S1 | The local model reads the question with the chat, writes "Understood: …", picks: laptop / tools / search | `engine/src/research.rs` `plan_messages`, `parse_plan` |
| S2 | Free, no key: known sources first (Open-Meteo weather, open exchange-rate list, Wikipedia), then DuckDuckGo's plain results page; Brave archived | `engine/src/freesearch.rs`, `archive/brave_search/` |
| S3 | The model writes 2–3 searches (Arabic + English), reads the best pages, searches again if something is missing; ≤ 3 rounds (deep: ≤ 5), each step shown live, Stop works | `research.rs` `parse_more`, `desktop/src-tauri/src/web_turn.rs` `research` |
| S4 | Numbers in the answer checked by code against the source texts; "couldn't confirm" otherwise; count of sources per number; citations [n] with the time | `research.rs` `check_numbers` |
| S5 | The model finds names/companies; code finds phones, amounts, emails, IDs and re-checks every search line; private → ask first | `research.rs` `safe_queries` + `web.rs` |
| S6 | Switch Off at start; sources with times; "may be old"; every search in Activity | unchanged |
| S7 | Speed measured on the PX13 (targets: known 1–2 s, normal 3–6 s, hard 15–20 s) | waiting for the PX13 |
| S8 | Pass rate per model reported honestly | waiting for the PX13 |

**Deep research (Ali's note):** saying "deep research / ابحث بعمق / بحث مفصل" (or the model judging the question needs it) gives up to 5 rounds, 8 pages a round, and a structured report with headings and citations, in the normal chat bubble. A special report screen is a new design: it needs a mock-up and Ali's OK first.

**Honest limit:** this build machine's network blocks DuckDuckGo, Wikipedia and Open-Meteo, so the parsers are built from the sites' known page/JSON shapes and tested with fakes and generators. The first real check is on the PX13. If DuckDuckGo blocks plain requests there, the next step is the approved hidden in-app window (K1) and then the visible panel (K2).
