# Archived: the separate "which skill?" request before each answer

**Why archived (2026-12-09):** Ali picked SK-U2 ("exactly like Claude in everything"): the answering model
itself sees each switched-on skill's name and description and opens a skill with the `read_skill` tool
only when it fits, and it may use more than one skill in one answer. The old way asked the model a
separate question first ("which one skill?", JSON), read only that one skill, and then asked again which
extra files to read: two extra requests per question and never more than one skill.

| File | Was at | What it did |
|------|--------|-------------|
| `chat_skill_step.rs` | `ChatDesk::skill_step` in `app/desktop/src-tauri/src/chat.rs` | the pick request (word-match hint + names and descriptions), the files request, the skill note |
| `skills_chat_tests.rs` | `app/desktop/src-tauri/tests/skills_chat.rs` | 4 tests with a pretend engine |

The engine helpers it used (`pick`, `pick_messages`, `parse_pick`, `files_messages`, `parse_files`,
`skill_note` in `app/engine/src/skills.rs`) are still there and still tested.

**To bring it back with one prompt:** "Bring back the skill pre-pick from `archive/skill-prepick/` as a
fallback for models that can't call tools."
