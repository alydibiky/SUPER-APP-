# Archived: web search through Brave (needs a key)

**Why archived (2026-12-04):** Ali: "I don't want Brave because it needs an API key." He approved the
smart free search instead (S1–S8, `docs/WEB_SEARCH.md`), which needs no key.

**What is here** (copied from commit 13efabb, as it was when it worked and was tested):

| File | Was at | What it did |
|------|--------|-------------|
| `websearch.rs` | `app/engine/src/websearch.rs` | Brave request URL, reading Brave's JSON answer, error codes (no key, bad key, limit), plus the page-text reader that is still used |
| `websearch_tests.rs` | `app/engine/tests/websearch.rs` | 13 tests (10k / held-out / 2.5k generators) |
| `web_turn.rs` | `app/desktop/src-tauri/src/web_turn.rs` | the chat-turn decision with a key, the settings file with the key, the `Brave` searcher |
| `SettingsScreen.tsx` | `app/desktop/src/SettingsScreen.tsx` | Settings → Internet with the key field (shows only the last 4 characters, remove asks first) |

**To bring it back with one prompt:** "Bring back Brave search from `archive/brave_search/` as a second
searcher next to the free one." The page reader (`page_text`, `text_of`, `sources_note`) never left
`app/engine/src/websearch.rs`; only the Brave parts need restoring, plus the key field and the
`set.key*` texts in `i18n.ts` (they are in git history at 13efabb).
