// Ali's pick 2026-12-10 ("do what's best"): every answer's steps fold like Claude's, but results and failures stay out.
import { describe, expect, it } from "vitest";
import type { ToolNote } from "../src/chat";
import { foldSteps, stepShown } from "../src/skillsText";

function rng(seed: number) { let s = (seed * 2654435761) >>> 0 || 1; return () => { s ^= s << 13; s >>>= 0; s ^= s >>> 17; s ^= s << 5; s >>>= 0; return s / 2 ** 32; }; }
const TOOLS = ["calc", "remember", "forget", "save_assistant", "maths", "make_file", "own_file", "excel_folder", "web_search", "memory", "run_code", "library", "calendar"];

function note(r: () => number): { note: ToolNote; done: boolean; result: boolean } {
  const tool = TOOLS[Math.floor(r() * TOOLS.length)];
  const ok = r() < 0.8, done = r() < 0.85, withRes = r() < 0.5;
  const n: ToolNote = { tool, ok, input: "", output: "" };
  if (tool === "maths" && withRes) n.maths = { req: {} } as never;
  if (tool === "make_file" && withRes) n.file = { path: r() < 0.9 ? "C:/out/q.xlsx" : "" } as never;
  if (tool === "own_file" && withRes) n.own = {} as never;
  if (tool === "remember" && withRes) { n.output = r() < 0.8 ? "saved" : "not_saved"; if (r() < 0.9) n.memory_id = 7; }
  if (tool === "forget" && withRes) { n.output = "forgot"; n.forgot = r() < 0.8 ? [3] : []; }
  if (tool === "save_assistant" && withRes) { n.output = "saved"; if (r() < 0.9) n.group = "Quotes"; }
  if (tool === "excel_folder" && withRes) n.excel = { sources: r() < 0.7 ? [{ file: "a.xlsx", sheet: "S" }] : [] } as never;
  if (tool === "run_code" && withRes) n.code = { code: "print(1)", stdout: "1" } as never;
  const result = tool === "calc" || (tool === "maths" && !!n.maths) || (tool === "make_file" && ok && !!n.file?.path) || (tool === "own_file" && !!n.own)
    // 2026-12-10 merge with the helper's rule: any Excel search result stays ("nothing found" is read too), and code
    // with its output stays
    || tool === "excel_folder" || (tool === "run_code" && !!n.code)
    || (tool === "remember" && n.output === "saved" && n.memory_id === 7) || (tool === "forget" && (n.forgot?.length ?? 0) > 0)
    || (tool === "save_assistant" && n.output === "saved" && !!n.group);
  return { note: n, done, result };
}

function check(seed: number): string[] {
  const r = rng(seed), bad: string[] = [];
  const kinds = ["read", "file", "scripts_ready", "skipped"];
  const skills = Array.from({ length: r() < 0.5 ? 0 : Math.floor(r() * 4) }, () => ({ step: kinds[Math.floor(r() * 4)], name: "crane-quotation", detail: "" }));
  const tools = Array.from({ length: Math.floor(r() * 7) }, () => note(r));
  const working = r() < 0.3;
  const f = foldSteps(skills, tools, working);
  const all = [...f.folded, ...f.shown].sort((a, b) => a - b);
  if (all.join() !== tools.map((_, i) => i).join()) bad.push("a step lost or doubled");
  if (working && f.shown.length) bad.push("results shown outside while still working");
  tools.forEach((x, i) => {
    const mustShow = !working && x.done && (!x.note.ok || x.result);
    if (mustShow !== f.shown.includes(i)) bad.push(`step ${i} ${x.note.tool} ok=${x.note.ok} result=${x.result}: shown=${f.shown.includes(i)}`);
  });
  skills.forEach((k, i) => {
    if ((!working && k.step === "skipped") !== f.skillsShown.includes(i)) bad.push(`skill step ${i} ${k.step}: shown=${f.skillsShown.includes(i)}`);
  });
  if ([...f.skillsFolded, ...f.skillsShown].sort().join() !== skills.map((_, i) => i).join()) bad.push("a skill step lost or doubled");
  if (f.n !== f.skillsFolded.length + f.folded.length) bad.push("count wrong");
  if (f.box !== f.n > 0) bad.push("box wrong");
  return bad;
}

describe("fold every answer's steps (results and failures stay out)", () => {
  it("2,500 + 10,000 + held-out 10,000 answers: 0 wrong", () => {
    for (const [a, n] of [[1, 2500], [5001, 10000], [770001, 10000]]) {
      let wrong = 0; const ex: unknown[] = [];
      for (let s = a; s < a + n; s++) { const b = check(s); if (b.length) { wrong++; if (ex.length < 3) ex.push([s, b]); } }
      expect(wrong, JSON.stringify(ex)).toBe(0);
    }
  });
  it("examples", () => {
    const m: ToolNote = { tool: "maths", ok: true, input: "", output: "", maths: { req: {} } as never };
    const w: ToolNote = { tool: "web_search", ok: true, input: "", output: "" };
    const fail: ToolNote = { tool: "web_search", ok: false, input: "", output: "" };
    expect(foldSteps([], [{ note: w, done: true }, { note: m, done: true }], false)).toMatchObject({ box: true, folded: [0], shown: [1], n: 1 });
    expect(foldSteps([], [{ note: m, done: true }], false).box).toBe(false);          // only a result: no empty box
    expect(foldSteps([], [{ note: w, done: true }, { note: m, done: true }], true).shown).toEqual([]); // working: all inside, open
    expect(stepShown(fail, true)).toBe(true);                                         // a failure is never hidden
    expect(foldSteps([], [], false).box).toBe(false);
    expect(foldSteps([{ step: "skipped", name: "q", detail: "" }], [], false)).toMatchObject({ box: false, skillsShown: [0] });
  });
});
