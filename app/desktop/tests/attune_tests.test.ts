// QA2 Attune tests (preview, same rules as attune_test_desk.rs): the approved example's numbers, the steps checked,
// a send step asks first; Skip it is honoured.
import { beforeEach, describe, expect, it } from "vitest";
import { atAnswer, atCheck, atRun, atSave, atView, atWrite, resetAttunePreview } from "../src/attuneTests";
import { STRINGS, t } from "../src/i18n";

const wait = (ms: number) => new Promise((r) => setTimeout(r, ms));
async function until(f: () => Promise<boolean>) { for (let i = 0; i < 200; i++) { if (await f()) return; await wait(30); } throw new Error("timeout"); }

describe("Attune tests (QA2)", () => {
  beforeEach(() => resetAttunePreview());
  it("the approved example: 11 steps, 10 pass, step 5 expected 1,250, the screen said 1,025", async () => {
    const w = await atWrite("check adding 250 to the budget gives the right total, then add a task “Buy safety shoes”");
    expect(w.steps.length).toBe(11);
    expect(w.asks).toEqual([]);
    await atRun("t1");
    await until(async () => !(await atView()).run.running);
    const r = (await atView()).run;
    expect(r.done!.steps.filter((s) => s.ok).length).toBe(10);
    const bad = r.done!.steps.find((s) => s.ok === false)!;
    expect([bad.n, bad.expected, bad.got]).toEqual([5, "1,250", "Total: 1,025 EGP"]);
    expect(t("en", "qa.differed", { n: bad.n, want: bad.expected, got: bad.got })).toBe("Step 5: expected 1,250 · the screen said “Total: 1,025 EGP”");
    expect((await atView()).store.tests[0].last).toMatchObject({ passed: false, ok: 10, total: 11 });
  });
  it("steps checked: not understood or nothing checked → said in words", async () => {
    await expect(atCheck("open Budgets\nwiggle the phone")).rejects.toThrow("step 2 isn't understood");
    await expect(atCheck("open Budgets\ntap Add")).rejects.toThrow("nothing is checked");
    expect((await atCheck("open Budgets\ntap Send report\ncheck the screen shows Sent")).asks).toEqual([2]);
  });
  it("a send step asks first; Skip it skips only that step", async () => {
    const x = await atSave("", "Send report", "send the report", "open Tasks\ntap Send report\ncheck the screen shows Tasks");
    await atRun(x.id);
    await until(async () => !!(await atView()).run.asking);
    expect((await atView()).run.asking).toEqual([2, "tap Send report"]);
    await atAnswer(false);
    await until(async () => !(await atView()).run.running);
    const s = (await atView()).run.done!.steps;
    expect(s.map((q) => q.ok)).toEqual([true, null, true]);
    expect(s[1].detail).toBe("skipped by you");
  });
  it("English lines for the screen", () => {
    for (const k of ["qa.title", "qa.adbBody", "qa.usb4", "qa.askBody", "qa.asksFirst"]) expect(Object.keys(STRINGS.en)).toContain(k);
  });
});
