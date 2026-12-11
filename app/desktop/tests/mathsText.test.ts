// X-U1–U4: the maths card and panel lines (src/mathsText.ts), on Ali's examples and a generator.
import SOLVER from "../../sidecar/maths/solver.py?raw";
import { describe, expect, it } from "vitest";
import type { MathsDetail, MathsReq } from "../src/chat";
import { STRINGS } from "../src/i18n";
import { PREVIEW_MATHS } from "../src/mathsPreview";
import { answerMaths, chatAsk, kindLine, OPS, panelFrom, panelRequest, parseMatrix, pretty, stepLine, stepsButton, understoodMaths } from "../src/mathsText";

const strip = (s: string) => s.replace(/[⁨⁩]/g, "");
const detail = (i: number): MathsDetail => {
  const p = PREVIEW_MATHS[i];
  const r = p.result as unknown as MathsDetail;
  return { req: p.req as unknown as MathsReq, understood: r.understood, answer: r.answer, steps: r.steps, real_count: r.real_count, complex_count: r.complex_count, long_exact: r.long_exact };
};

describe("Ali's examples (real helper results)", () => {
  it("X-U1/X-U2: x² − 25x + 150 = 0", () => {
    const d = detail(0);
    expect(strip(understoodMaths(d))).toBe("x² − 25x + 150 = 0");
    expect(strip(answerMaths(d))).toBe("x = 10 , x = 15");
    expect(kindLine("en", "exact", true, d)).toEqual({ text: "Exact · ✓ checked (put back → 0)", warn: false });
    expect(stepsButton("en", d.steps.length, false)).toBe("Show steps (5)");
    const lines = d.steps.map((s) => stepLine("en", s));
    expect(lines.map((l) => l.say)).toEqual(["Write it as one side = 0", "Factor it", "A product is 0 when one of its factors is 0", "The answers", "Check: put each answer back, it gives 0"]);
    expect(strip(lines[1].math)).toBe("(x − 15)·(x − 10) = 0");
    expect(lines.every((l) => l.ok)).toBe(true);
  });
  it("X-U4: x⁵ − x + 1 = 0 is approximate, in coral, with the counts", () => {
    const d = detail(1);
    expect(kindLine("en", "approximate", true, d)).toEqual({ text: "Approximate: this one has no exact formula; 1 real answer, 4 complex", warn: true });
    expect(strip(answerMaths(d))).toBe("x ≈ -1.1673040");
  });
  it("integral: checked by differentiating back", () => {
    const d = detail(2);
    expect(strip(answerMaths(d))).toBe("(x − 1)·e^(x) + C");
    expect(kindLine("en", "exact", true, d).text).toBe("Exact · ✓ checked (its derivative gives it back)");
  });
  it("very long exact formula → decimals marked ≈, coral; unchecked → coral warning", () => {
    const d = { ...detail(0), long_exact: true };
    expect(kindLine("en", "approximate", true, d).text).toMatch(/^≈ The exact formula is very long/);
    expect(kindLine("en", "exact", false, detail(0))).toEqual({ text: "⚠ The check did not confirm this answer", warn: true });
    expect(kindLine("en", "cant", false, { ...detail(0), answer: [] }).warn).toBe(true);
  });
  it("a step that failed its check is never shown with ✓", () => {
    const l = stepLine("en", { say: "factor", math: "(x - 10)*(x - 16) = 0", ok: false });
    expect(l.ok).toBe(false);
  });
});

describe("every step the helper can make has its sentence", () => {
  it("all _step(\"…\") words in solver.py are in English (no raw code word on screen)", () => {
    const src = SOLVER;
    const says = new Set([...src.matchAll(/_step\("([a-z_0-9]+)"/g)].map((m) => m[1]).concat(["simplify", "factor", "expand"]));
    expect(says.size).toBeGreaterThan(25);
    for (const s of says) expect(STRINGS.en, s).toHaveProperty("maths.step." + s);
    for (const o of OPS) expect(STRINGS.en).toHaveProperty("maths.op." + o);
  });
});

describe("pretty maths", () => {
  it.each([
    ["x^2 - 25*x + 150 = 0", "x² − 25x + 150 = 0"],
    ["3*x^10 + 2^(1/3)", "3x¹⁰ + 2^(1/3)"],
    ["-1/2 - sqrt(3)*I/2", "-1/2 − √(3)·i/2"],
    ["x^(-1)", "x^(-1)"],
    ["x^-2", "x⁻²"],
  ])("%s", (a, b) => expect(pretty(a)).toBe(b));
});

// ---------- generator: the panel's fields ↔ requests, 2,500 cases with HARD spacing ----------
function rng(seed: number) { let s = seed >>> 0; return () => ((s = (s * 1664525 + 1013904223) >>> 0) / 2 ** 32); }
const pick = <T,>(r: () => number, a: readonly T[]) => a[Math.floor(r() * a.length)];
const EXPRS = ["x^2 - 5x + 6 = 0", "x*exp(x)", "sin(x)/x", "(x^2-1)/(x-1)", "3x + 4 = 10", "x^5 - x + 1 = 0", "sqrt(x) + 1/x", "a*x^2 + b"];

function genCase(seed: number, hard: boolean): { fields: ReturnType<typeof panelFrom>; want: MathsReq | "error" } {
  const r = rng(seed);
  const op = pick(r, OPS);
  const sp = (s: string) => (hard ? pick(r, ["", " ", "  ", "\t"]) + s + pick(r, ["", " ", "\n"]) : s);
  if (op === "det" || op === "inverse") {
    const n = 1 + Math.floor(r() * 4), m = r() < 0.1 ? n + 1 : n; // 10 % uneven: must be refused
    const rows = Array.from({ length: n }, (_, i) => Array.from({ length: i === 0 ? m : n }, () => String(Math.floor(r() * 41) - 20)));
    const sepC = hard ? pick(r, [",", " ", ", ", "،", "  "]) : " ";
    const sepR = hard ? pick(r, ["\n", ";", " ; ", "\n\n"]) : "\n";
    const text = (hard && r() < 0.3 ? "[" : "") + rows.map((row) => row.join(sepC)).join(sepR) + (hard && r() < 0.3 ? "]" : "");
    return { fields: { op, expr: "", matrix: text, v: "", from: "", to: "", at: "" }, want: m !== n && n > 1 ? "error" : { op, matrix: rows } };
  }
  const several = op === "solve" && r() < 0.25;
  const exprs = several ? ["x + y = 3", "x - y = 1"] : [pick(r, EXPRS)];
  const v = r() < 0.4 ? pick(r, ["x", "y", "t"]) : "";
  const from = op === "integrate" && r() < 0.5 ? String(Math.floor(r() * 5)) : "";
  const to = from ? String(5 + Math.floor(r() * 5)) : "";
  const at = op === "limit" ? pick(r, ["", "0", "1", "oo"]) : "";
  const fields = { op, expr: exprs.map(sp).join(";"), matrix: "", v: sp(v), from: sp(from), to: sp(to), at: sp(at) };
  const want: MathsReq = { op };
  if (several) want.exprs = exprs; else want.expr = exprs[0];
  if (v && op !== "evaluate") want.var = v;
  if (from) { want.from = from; want.to = to; }
  if (op === "limit") want.at = at || "0";
  return { fields, want };
}

function runGen(from: number, n: number, hard: boolean) {
  const bad: string[] = [];
  const shapes = new Set<string>();
  for (let i = 0; i < n; i++) {
    const { fields, want } = genCase(from + i, hard);
    const got = panelRequest(fields);
    // a shape = which fields + op + each HARD feature on its own (tab, double space, line break, Arabic comma, brackets, ";")
    const all = fields.expr + "|" + fields.matrix + "|" + fields.v + fields.from + fields.to + fields.at;
    shapes.add(JSON.stringify(Object.keys(want === "error" ? { e: 1 } : want).sort()) + fields.op + [/\t/, / {2}/, /\n/, /،/, /\[/, /;/, /, /].map((re) => (re.test(all) ? 1 : 0)).join(""));
    if (want === "error") { if (!("error" in got)) bad.push(JSON.stringify({ fields, got })); continue; }
    if (JSON.stringify(got) !== JSON.stringify(want)) { bad.push(JSON.stringify({ fields, got, want })); continue; }
    // Edit / Open in panel: the request goes into the fields and comes back the same
    const back = panelRequest(panelFrom(want));
    if (JSON.stringify(back) !== JSON.stringify(want)) bad.push("round trip " + JSON.stringify({ want, back }));
    if (!chatAsk(want).includes(want.matrix ? JSON.stringify(want.matrix) : (want.exprs ?? [want.expr]).join(" ; "))) bad.push("chat " + chatAsk(want));
  }
  return { bad, shapes: shapes.size };
}

describe("panel generator", () => {
  it("2,500 cases (half HARD): every field set gives exactly the request, and Edit gives it back", () => {
    const a = runGen(1, 1250, false), b = runGen(50_001, 1250, true);
    expect([...a.bad, ...b.bad].slice(0, 3)).toEqual([]);
    console.log(`panel generator: 2,500 cases, 0 wrong, ${a.shapes + b.shapes} shapes`);
    expect(a.shapes + b.shapes).toBeGreaterThan(60);
  });
  it("matrix reading: sizes over 8 × 8 and uneven rows are refused", () => {
    expect(parseMatrix("1 2\n3 4")).toEqual([["1", "2"], ["3", "4"]]);
    expect(parseMatrix("[[1, 2], [3, 4]]")).toEqual([["1", "2"], ["3", "4"]]);
    expect(parseMatrix("1 2\n3")).toBeNull();
    expect(parseMatrix(Array.from({ length: 9 }, () => "1").join("\n"))).toBeNull();
    expect(parseMatrix("")).toBeNull();
  });
  it("an empty box is not sent", () => {
    expect(panelRequest({ op: "solve", expr: "  ", matrix: "", v: "", from: "", to: "", at: "" })).toEqual({ error: "maths.panel.expr" });
  });
});

describe("Ali's PX13 2026-12-10: 777 × 276 ÷ 3.5", () => {
  // the real solver's result after the fix (test_solver.py check_decimals): exact, the sum as typed
  const d: MathsDetail = { req: { op: "evaluate", expr: "777*276/3.5" } as unknown as MathsReq, understood: ["777 × 276 ÷ 3.5"], answer: ["61272"], steps: [{ say: "value", math: "61272", ok: true }] };
  it("shows 61,272, exact, and the sum as typed", () => {
    expect(strip(answerMaths(d))).toBe("61,272");
    expect(strip(understoodMaths(d))).toBe("777 × 276 ÷ 3.5");
    expect(kindLine("en", "exact", true, d).warn).toBe(false);
  });
  it("groups only whole parts of 5+ digits, never after the point, never inside algebra", () => {
    const ev = (a: string) => strip(answerMaths({ ...d, answer: [a] }));
    expect(ev("1234567.123456")).toBe("1,234,567.123456");
    expect(ev("1234")).toBe("1234");
    expect(ev("-0.5")).toBe("-0.5");
    expect(ev("≈ 23024.0156937511")).toBe("≈ 23,024.0156937511");
    expect(strip(answerMaths({ ...d, req: { op: "solve", expr: "x = 12345" } as unknown as MathsReq, answer: ["x = 12345"] }))).toBe("x = 12345");
  });
});
