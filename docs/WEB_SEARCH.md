# Web search — approved design (Ali's OK, 2026-12-04)

Build exactly this. Mock-up: https://claude.ai/artifact/TcUiNiqmx2jwfGLLxn2VST (`mockups/web_search_combined.html`). Picks: W1; W2 (to be togglable in the settings); W3. U1–U7 ✓, OK ✓.

- **U1** Code checks every question for "needs the internet" (today's prices and rates, news, weather, results, links, "latest", "دوّر على النت") and says why. Sums, dates, his files and explanations never need it. → `app/engine/src/web.rs` `needs_web` (built, tested).
- **U2** Setting "Search the web by myself" / "دوّر على النت لوحدك" in Settings → Internet. **Starts Off.**
- **U3** Off: asks every time, shows the exact words to send, offers "Answer without internet" (screen A).
- **U4** On: searches by itself with a visible line (what it searched for) and Stop (screen B).
- **U5** Private things (client names, amounts, phone numbers, emails, IDs, words from his files or chats) always ask first, even when On, and offer a search without them (screen C). → `private_parts` / `without_private` (built, tested).
- **U6** Every web answer names its sources with a link and the time each page was opened; every search is listed in Activity.
- **U7** No internet: say so and answer from the laptop, marked "may be old".

Open: which search service, and how anonymous (Ali asked "can u make the web search anonymous?"): options page.
