// LC5 Settings → Changes: the approved example, the stages each button moves, a red change needing two OKs.
import { beforeEach, describe, expect, it } from "vitest";
import { changeAsk, changeBack, changeDrop, changeOk, changeOkPlan, changesView, previewResetChanges } from "../src/changes";
import { t } from "../src/i18n";

describe("changes (LC5)", () => {
  beforeEach(() => previewResetChanges());

  it("shows the approved example with numbers that add up", async () => {
    const v = await changesView();
    expect(v.list.map((c) => c.stage)).toEqual(["plan", "tested", "on"]);
    const plan = v.list[0];
    expect(plan.understood).toEqual(["A Phone column after Customer", "Number from the customer card", "Tap to copy"]);
    expect(plan.preview).toContain("+20 100 000 0001");
    expect(plan.preview).not.toMatch(/<script|on\w+=|https?:/i);
    const on = v.list[2];
    expect(t("en", "ch.tests", { p: on.tests!.passed, n: on.tests!.passed })).toBe("tests 412/412 ✓");
    expect(on.files.reduce((s, f) => s + f.tests_added, 0)).toBeGreaterThan(0);
  });

  it("plan → OK, build it → switch on → back to before", async () => {
    let v = await changeOkPlan("c3");
    expect(v.list[0].stage).toBe("tested");
    v = await changeOk("c3");
    expect(v.list[0].stage).toBe("on");
    v = await changeBack("c3");
    expect(v.list[0].stage).toBe("undone");
  });

  it("a red change needs your OK twice", async () => {
    let v = await changeOk("c2");
    expect(v.list[1]).toMatchObject({ stage: "tested", oks: 1 });
    v = await changeOk("c2");
    expect(v.list[1].stage).toBe("on");
  });

  it("Change something drops the plan; a new ask makes a new plan in Ali's words", async () => {
    let v = await changeDrop("c3");
    expect(v.list[0].stage).toBe("dropped");
    v = await changeAsk("  اعمل عمود للتليفون  ");
    expect(v.list[0]).toMatchObject({ stage: "plan", ask: "اعمل عمود للتليفون" });
  });

  it("every Changes line has English", () => {
    for (const k of ["ch.title", "ch.red", "ch.switchOn2", "ch.back", "ch.st.failed"] as const) expect(t("en", k, { why: "x" })).not.toBe(k);
  });
});
