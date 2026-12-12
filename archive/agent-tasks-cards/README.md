# Your tasks — one card per task (TL1, as first built for LC2)

Replaced on 2026-12-12 by the Duet-like Tasks screen (Ali's pick **TLD**, `app/desktop/src/TasksBoard.tsx`).
This is the first look: every task as a full card (instruction, days and time, next run, last report, Run now /
Change / Delete) in Automations. To bring it back: copy `AgentTasks.tsx` to `app/desktop/src/`, import it in
`AutomationsScreen.tsx` and render `<AgentTasks lang={lang} onOpenChat={onOpenChat} />` after the header row.
It uses the same `agent.ts` functions (tasksView, tasksSave, tasksSwitch, tasksDelete, tasksRunNow), which still exist.
