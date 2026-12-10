// Ali 2026-12-10: "fold every answer like claude": any answer with steps (skills or tools) folds into "✓ N steps"
import { describe, expect, it } from "vitest";
import { stepCount, stepsSummary } from "../src/skillsText";

describe("every answer folds its steps", () => {
  it("counts tool steps even when no skill was used", () => {
    expect(stepCount([], [{}, {}, {}])).toBe(3);
    expect(stepCount(null, [{}])).toBe(1);
  });
  it("counts skills and tools together", () => {
    expect(stepCount([{}, {}], [{}])).toBe(3);
  });
  it("no steps → no box", () => {
    expect(stepCount(undefined, undefined)).toBe(0);
    expect(stepCount([], [])).toBe(0);
  });
  it("the folded line says how many", () => {
    expect(stepsSummary("en", 3, true)).toBe("✓ 3 steps");
  });
});

import { keepsInSight } from "../src/toolsText";
import type { CodeDetail, FileDetail, ToolNote } from "../src/chat";
const note = (x: Partial<ToolNote>) => ({ tool: "remember", ok: true, input: "", output: "", ...x }) as ToolNote;
describe("what stays in sight when the steps fold", () => {
  it("plain step lines fold", () => {
    expect(keepsInSight(note({ tool: "read_skill", output: "ok" }))).toBe(false);
  });
  it("results Ali reads or presses stay", () => {
    expect(keepsInSight(note({ tool: "make_file", file: { path: "C:/a.docx" } as FileDetail }))).toBe(true);
    expect(keepsInSight(note({ tool: "excel_folder" }))).toBe(true);
    // the calculator's result is the checked number Ali reads (wired into the chat after this test was first written;
    // 2026-12-10 merge: it was "folds" here, the rule now keeps it in sight)
    expect(keepsInSight(note({ tool: "calc", output: "ok" }))).toBe(true);
    expect(keepsInSight(note({ tool: "run_code", code: { code: "print(1)", stdout: "1", stderr: "", saved: [], not_saved: [] } as unknown as CodeDetail }))).toBe(true);
    expect(keepsInSight(note({ tool: "remember", output: "saved", memory_id: 3 }))).toBe(true);
  });
  it("anything that went wrong stays", () => {
    expect(keepsInSight(note({ tool: "calc", ok: false }))).toBe(true);
  });
});
