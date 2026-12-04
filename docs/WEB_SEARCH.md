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
