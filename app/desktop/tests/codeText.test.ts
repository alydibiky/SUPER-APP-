// C-AI + C-U1–U4 on screen: the "Ran code in the locked box" line, tries, saved files, refusals, the
// Allow once / No question, and the turn state. English-first (Ali, 2026-12-05). Then a generator.
import { describe, expect, it } from "vitest";
import { apply, newTurn } from "../src/chatText";
import { codeAskFiles, codeAskLine, toolCheckLine, toolDoneLine, toolWorkingLine } from "../src/toolsText";
import { skillStepLine } from "../src/skillsText";
import type { CodeAsk, CodeDetail, ToolNote } from "../src/chat";

const ISO = (x: string) => `⁨${x}⁩`;
const det = (o: Partial<CodeDetail> = {}): CodeDetail => ({ code: "print(1)", stdout: "1\n", stderr: "", exit: 0, timed_out: false, ms: 60, tries: 1, internet: false, saved: [], not_saved: [], ...o });
const note = (output: string, d: Partial<CodeDetail> = {}): ToolNote => ({ tool: "run_code", ok: output === "ok" || output.startsWith("saved"), input: "Average day rate", output, code: det(d) });

describe("code box lines", () => {
  it("each outcome", () => {
    expect(toolWorkingLine("en", note(""))).toBe(`💻 Running code in the locked box: ${ISO("Average day rate")}…`);
    expect(toolDoneLine("en", note("ok"))).toBe(`💻 Ran code in the locked box: ${ISO("Average day rate")}`);
    expect(toolDoneLine("en", note("ok", { tries: 2 }))).toBe(`💻 Ran code in the locked box: ${ISO("Average day rate")} · worked on try 2`);
    expect(toolDoneLine("en", note("saved:2"))).toBe(`💻 Ran code in the locked box: ${ISO("Average day rate")} · saved 2 file(s)`);
    expect(toolDoneLine("en", note("failed", { tries: 3 }))).toBe(`💻 The code failed (try 3 of 3): ${ISO("Average day rate")}`);
    expect(toolDoneLine("en", note("timed_out"))).toContain("longer than 10 seconds");
    expect(toolDoneLine("en", note("stopped"))).toBe("💻 Stopped after 3 tries; the AI explains what went wrong.");
    expect(toolDoneLine("en", note("refused:internet"))).toBe(`💻 Not run: you said No to the internet for ${ISO("Average day rate")}`);
    expect(toolDoneLine("en", note("refused:file"))).toBe("💻 Not run: the code asked for a file you didn't name.");
    expect(toolDoneLine("en", note("refused:nobox"))).toBe("💻 Not run: the locked box isn't ready on this computer.");
    expect(toolDoneLine("en", note("refused:other"))).toBe(`💻 Not run: ${ISO("Average day rate")}`);
    // English-first: the Arabic view shows the English line until the Arabic pass
    expect(toolDoneLine("ar", note("ok"))).toBe(toolDoneLine("en", note("ok")));
    expect(skillStepLine("en", { step: "scripts_ready", name: "fleet-costs", detail: "" })).toBe(`🧩 ${ISO("fleet-costs")} has scripts; they run only in the locked code box.`);
  });
  it("one number reads right", () => {
    expect(toolCheckLine("en", { numbers: 1, unknown: [], verdict: "ok" })).toBe("✓ Checked by code: the number matches the tools' results.");
    expect(toolCheckLine("en", { numbers: 4, unknown: [], verdict: "ok" })).toBe("✓ Checked by code: all 4 numbers match the tools' results.");
  });
  it("the question", () => {
    const save: CodeAsk = { id: 1, why: "save", purpose: "Rate table", code: "x", files: [["rates.csv", 66], ["big.xlsx", 20480]] };
    expect(codeAskLine("en", save)).toBe("The code made 2 file(s). Save to Documents › Super App › Code results? An existing file is never replaced.");
    expect(codeAskFiles(save)).toEqual([`${ISO("rates.csv")} · 66 B`, `${ISO("big.xlsx")} · 20 KB`]);
    expect(codeAskLine("en", { ...save, why: "internet", files: [] })).toBe(`The code wants to use the internet: ${ISO("Rate table")}`);
  });
  it("the turn: the question shows while waiting and goes when the tool finishes", () => {
    const ask: CodeAsk = { id: 7, why: "save", purpose: "p", code: "x", files: [["a.csv", 1]] };
    let tn = apply(newTurn("make the table"), { kind: "tool", phase: "call", note: note("") });
    tn = apply(tn, { kind: "code_ask", ask });
    expect(tn.codeAsk).toEqual(ask);
    tn = apply(tn, { kind: "tool", phase: "call", note: note("") });
    expect(tn.codeAsk).toEqual(ask);
    tn = apply(tn, { kind: "tool", phase: "done", note: note("saved:1") });
    expect(tn.codeAsk).toBeUndefined();
  });
});

function rng(s: number) { let x = s * 2654435761 >>> 0 || 1; return () => { x ^= x << 13; x >>>= 0; x ^= x >>> 17; x ^= x << 5; x >>>= 0; return x; }; }
const OUTS = ["ok", "saved:1", "saved:3", "failed", "timed_out", "stopped", "refused:internet", "refused:file", "refused:nobox", "refused:empty", "refused:code", "refused:weird"];
const PURPOSES = ["Average day rate", "اجمع ساعات الونش", "Read fleet.csv 🏗️", "  spaces  and\nnew line ", "‏متوسط الأسعار", "x".repeat(300)];
function run(seed: number, n: number) {
  const r = rng(seed); const pick = <T,>(a: T[]) => a[r() % a.length];
  const fails: string[] = []; const shapes = new Set<string>();
  for (let i = 0; i < n; i++) {
    const out = pick(OUTS); const purpose = pick(PURPOSES); const tries = 1 + (r() % 4);
    const nt: ToolNote = { tool: "run_code", ok: !out.startsWith("refused") && out !== "failed", input: purpose, output: out, code: det({ tries }) };
    const line = r() % 3 ? toolDoneLine("en", nt) : toolWorkingLine("en", nt);
    shapes.add(out + (tries > 1));
    const showsPurpose = !["stopped", "refused:file", "refused:nobox", "refused:empty"].includes(out) && Array.from(purpose).length <= 120;
    const why = /\{\w+\}|undefined|null|NaN/.test(line) ? "placeholder" : !line.startsWith("💻") ? "no icon" : showsPurpose && !line.includes(ISO(purpose)) ? "purpose changed" : Array.from(line).length > 260 ? "too long" : "";
    if (why && fails.length < 5) fails.push(`${seed}#${i} ${why}: ${line}`);
  }
  return { fails, shapes: shapes.size };
}
describe("code box lines, generator", () => {
  it("2,500 sample every run", () => { const x = run(51, 2500); expect(x.fails).toEqual([]); expect(x.shapes).toBeGreaterThanOrEqual(20); });
  it("10,000 + held-out", () => { for (const s of [52, 99_017]) expect(run(s, 10000).fails).toEqual([]); });
});
