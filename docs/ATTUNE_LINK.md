# Attune link — message format v1 (AT-U6)

Ali's picks W3 + H1 + P1 + A3, OK'd lines AT-U1…AT-U6 (2026-12-09, `mockups/picks_combined_1209.html`).
Attune itself is **not changed now**. This page is what the Attune team needs to add their side later.
The Super App side is built: `app/phonelink/src/attune.rs` (format, phone waiting list),
`app/desktop/src-tauri/src/attune_link.rs` (rules, money checks, ask cards), Settings → Attune link.

## How Attune reaches the laptop (AT-U2, AT-U4)
- Only through the Super App's **paired, encrypted phone link** (iroh: both ends prove their key; direct on the home
  Wi-Fi, through a relay that only passes sealed packets when away). No open address on the Wi-Fi, no web server.
- Its own channel name in the handshake: **`superapp/attune/1`** (the phone app's channel is `superapp/phone/1`).
- Only a phone Ali paired gets an answer; any other device gets `NotPaired`. Remove a device (Settings → Attune link →
  Remove, one tap) and Attune stops at once. Nothing for other (public) users is built.
- Frames: 4 bytes of length (big-endian), then JSON; one request per stream: `{"t":"req","body":{…}}` → one
  `{"t":"part","body":{…}}` → `{"t":"done"}`.

## The message
```json
{"v":1,"kind":"task|budget|receipt|ask_model","id":"r-12","made":1765353600000,"body":{…},"approved_by":"rule|ali"}
```
| field | meaning |
|---|---|
| `v` | always `1` now. Any other version is refused (never guessed). |
| `kind` | `task`, `budget`, `receipt` (laptop → Attune), `ask_model` (Attune → laptop). Any other kind is refused. |
| `id` | 1–80 characters: letters, digits, `-`, `_`. The same id is done once only (AT-U5). |
| `made` | when it was made, ms since 1970. Items go oldest first. |
| `approved_by` | `rule` (tasks under "go by themselves") or `ali` (his Send press). Budgets and receipts are **always** `ali`. Absent on `ask_model`. |

Bodies (amounts are strings with exactly 2 decimals and thousands commas, in EGP, e.g. `"2,370.00"`; a budget's
`left` may be below zero, `"-300.00"`, when it is over):
- `task`: `{"title"}`
- `receipt`: `{"label","amount","currency":"EGP","budget","photo":false}` — `photo` is `true` only when Ali ticked
  "send the photo too" on that card; otherwise the photo stays on the laptop (AT-U1).
- `budget`: `{"name","currency":"EGP","total","spent_before","receipts":[{"label","amount"}],"spent_now","left"}`.
  Code checks before the card is shown **and** before it goes: `spent_before + Σ receipts = spent_now` and
  `total − spent_now = left`, in whole piastres. A wrong sum (e.g. from the model) is refused with the right numbers.
- `ask_model`: `{"question"}` — a question for the laptop's own model. Only the `question` words go to the model
  (any other field is ignored; Attune can't search Ali's files, libraries, chats or memory). Answered once per id by
  the laptop's model, one at a time, only while its engine is idle.

## Requests on `superapp/attune/1`
| request body | answer |
|---|---|
| `{"op":"pull"}` | `{"items":[msg, …]}` — ready items, oldest first, at most 20 |
| `{"op":"got","ids":["t-1",…]}` | `{"delivered":n}` — each id marked delivered once, never offered again |
| `{"op":"send","msg":{…}}` (Attune → laptop: `ask_model` or a `task`) | `{"got":"q-1","again":false}`; a copy sent again answers `"again":true` and is not done twice |
| `send` of an `ask_model` | the same, plus `"answer"`: `{"id","state":"answered","text"}` (a copy sent again gets the stored answer, the model is not asked twice), `{"id","state":"writing"}`, `{"id","state":"busy","text":"Your laptop is busy; I'll answer when it's free."}` (engine busy/off, or no answer within 60 s; it still waits and is answered later) or `{"id","state":"failed","text":…}` |
| `{"op":"answer","id":"q-1"}` | the same `answer` object; `{"refused":"no_question"}` for an id the laptop never got |
| any request while the link is stopped | `{"refused":"link_off"}` (and no question is answered while it is stopped) |

## Rules (AT-U3)
Tasks: go by themselves · ask · off. Budgets and receipts: ask · off (never by themselves). One switch stops the link.

## Laptop off (AT-U5)
Items from Attune wait on the phone (`attune::Waiting`) and go once each, oldest first, when the laptop is back; a
line that drops after the laptop got an item makes the phone send it again, and the laptop's `Seen` ids answer
"again" without doing it twice. Checked with 10,000 generated days (+ a held-out seed): 0 failures.
