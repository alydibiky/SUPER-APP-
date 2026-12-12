// Your tasks (LC2 + LC3): the preview's buttons (same shapes as the laptop) and the reasons in words.
import { describe, expect, it } from "vitest";
import { taskError } from "../src/AgentTasks";
import { tasksDelete, tasksSave, tasksSwitch, tasksView } from "../src/agent";
import { STRINGS } from "../src/i18n";

describe("tasks preview", () => {
  it("shows the sample, adds, switches and deletes", async () => {
    const v = await tasksView();
    expect(v.tasks.map((r) => r.task.name)).toEqual(["New crane tenders", "Supplier order status"]);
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
    expect((await tasksDelete(row.task.id)).tasks.length).toBe(2);
  });
  it("says every reason in words, in English", () => {
    for (const k of ["no_name", "no_instruction", "bad_time", "bad_days", "too_many"]) expect(taskError("en", "Error: " + k)).not.toContain("_");
    expect(Object.keys(STRINGS.en).filter((k) => k.startsWith("tk.")).length).toBeGreaterThan(25);
  });
});
