// Your tasks (LC2 + LC3): the preview's buttons (same shapes as the laptop) and the reasons in words.
import { describe, expect, it } from "vitest";
import { taskError } from "../src/TasksBoard";
import { actionAnswer, board, previewStopRunning, tasksArchive, tasksComplete, tasksDelete, tasksPauseAll, tasksSave, tasksSwitch, tasksView } from "../src/agent";
import { itemLine } from "../src/TasksBoard";
import { STRINGS } from "../src/i18n";

describe("tasks preview", () => {
  it("shows the sample, adds, switches and deletes", async () => {
    const v = await tasksView();
    expect(v.tasks.map((r) => r.task.name)).toEqual(["New crane tenders", "Supplier order status", "Weekly invoice check"]);
    expect(v.tasks[0].days_words).toBe("working days (Egypt)");
    expect(v.tasks[0].task.runs[0].waiting).toBe(1);
    // 13 Dec 2026 09:00 Cairo is Sunday: the first working day after Thursday 10 Dec
    expect(new Date(v.tasks[0].next_ms!).toISOString()).toBe("2026-12-13T07:00:00.000Z");
    await expect(tasksSave("", " ", "x", 540, { kind: "every" })).rejects.toThrow("no_name");
    await expect(tasksSave("", "a", "x", 540, { kind: "pick", days: [] })).rejects.toThrow("bad_days");
    const a = await tasksSave("", "Morning prices", "Read the supplier portal prices", 450, { kind: "pick", days: [6, 0] });
    const row = a.tasks.find((r) => r.task.name === "Morning prices")!;
    expect([row.days_words, row.time]).toEqual(["Mon, Sun", "07:30"]);
    expect((await tasksSwitch(row.task.id, false)).tasks.find((r) => r.task.id === row.task.id)!.task.on).toBe(false);
    expect((await tasksDelete(row.task.id)).tasks.length).toBe(3);
  });
  it("TLD lists like Claude Duet: the numbers add up, and each button moves the right thing", async () => {
    let v = await tasksView();
    const n = (b = v.board) => [b.waiting.length, b.active.length, b.upcoming.length, b.resolved.length, b.all];
    // Waiting 1 (the interest email) + Active 1 (supplier portal) + Upcoming 2 + Resolved 2 ("No new tenders", invoices) = 6
    expect(n()).toEqual([1, 1, 2, 2, 6]);
    expect(v.board.waiting[0].cards![0].title).toBe("Gmail · send the interest email for 311/2026");
    expect(itemLine("en", v.board.waiting[0])).toBe("Gmail · send the interest email for 311/2026");
    expect(v.board.upcoming.map((u) => u.name)).toEqual(["Weekly invoice check", "New crane tenders"]); // Sun 08:30 before 09:00
    // Allow once: the card goes; the run still waits until Ali marks it complete
    expect(await actionAnswer("a1", true)).toBe("Sent (preview).");
    v = await tasksView();
    expect(v.board.waiting[0].cards).toEqual([]);
    v = await tasksComplete("t1", v.board.waiting[0].at_ms);
    expect(n()).toEqual([0, 1, 2, 3, 6]);
    v = await tasksPauseAll(true);
    expect([v.board.paused, v.board.upcoming.length]).toEqual([true, 0]);
    v = await tasksPauseAll(false);
    v = await tasksArchive("t3", true);
    expect([v.board.archived, v.board.scheduled, v.board.upcoming.length]).toEqual([["t3"], ["t1", "t2"], 1]);
    v = await tasksArchive("t3", false);
    previewStopRunning();
    v = await tasksView();
    expect(v.board.active.length).toBe(0);
    // the same rule as agent_tasks.rs: a failed run waits; a report only resolves itself
    const b = board([{ task: { ...v.tasks[0].task, id: "x", runs: [{ at_ms: 2, late: false, answer: "", waiting: 0, failed: true }, { at_ms: 1, late: false, answer: "ok", waiting: 0, failed: false }] }, next_ms: null, days_words: "", time: "" }], null, false, []);
    expect([b.waiting.length, b.resolved.length, b.upcoming.length]).toEqual([1, 1, 0]);
    expect(itemLine("en", b.waiting[0])).toContain("couldn't run");
  });
  it("says every reason in words, in English", () => {
    for (const k of ["no_name", "no_instruction", "bad_time", "bad_days", "too_many"]) expect(taskError("en", "Error: " + k)).not.toContain("_");
    expect(Object.keys(STRINGS.en).filter((k) => k.startsWith("tk.")).length).toBeGreaterThan(25);
  });
});
