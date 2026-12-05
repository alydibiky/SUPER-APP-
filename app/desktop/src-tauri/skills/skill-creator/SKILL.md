---
name: skill-creator
description: Make a new skill, or improve one, when Ali asks to "make a skill", "save this way as a skill", "اعمل مهارة" or "احفظ الطريقة دي كمهارة". Asks a few questions, writes the SKILL.md, tries it on examples, then offers Save.
license: MIT (written for the Super App)
---
# Making a skill

A skill is a short instruction file that teaches the app one kind of job. It uses the same format as
Claude's skills, so a skill made here also works in Claude.

## 1. Ask first (short)
Ask Ali at most 3 short questions, in his language, only about what you can't see in the chat:
- What job is it for, and what should the result look like?
- When should it be used (the words he would type)?
- Any fixed rules (currency, template, units, what must never happen)?
If the chat already shows a worked example ("save this way as a skill"), use it and ask only what is missing.

## 2. Write the skill
- `name`: lowercase English letters, digits and hyphens only, up to 64 characters (e.g. `crane-quotation`).
- `description`: one or two sentences (under 1024 characters) that say what it does AND when to use it,
  with the English and Egyptian Arabic words Ali would type. This line is how the skill gets picked.
- The instructions: numbered steps, short and exact. Say where numbers come from (Ali's memory,
  the chat, a tool) and that totals are checked by the app's calculator. Never invent prices or names.

## 3. Try it
Try the skill on 3 realistic example requests (in Ali's words, Arabic and English). For each, write one line:
the request → what the skill makes you do → right or wrong. If one is wrong, fix the skill and try again.

## 4. Hand it over
Put the finished skill in ONE fenced block that starts with ```skill and ends with ```, exactly:

```skill
---
name: example-name
description: What it does and when to use it.
---
1. First step.
2. Second step.
```

Then say in one line that Ali can press "Save to my skills" under the answer. Do not claim it is saved:
only Ali's tap saves it.
