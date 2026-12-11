// Design studio layout (KS1/KS2): the AI's kitchen is placed and checked to the millimetre. 2,500 random AI answers
// every run (STUDIO_FULL=1: 10,000 + held-out): a design is accepted exactly when the oracle here says every unit
// fits its wall (after the corner), nothing overlaps (tall units take the whole height), and every unit's numbers are
// valid. HARD: walls a few mm too short, odd widths, wall B in a line kitchen, a broken unit kind.
import { describe, expect, it } from "vitest";
import { designProblems, example, freeOnWall, fromAi, type AiDesign, type AiUnit } from "../src/studio/layout";

function rnd(seed: number) { let s = seed >>> 0 || 1; return () => { s ^= s << 13; s ^= s >>> 17; s ^= s << 5; return (s >>> 0) / 4294967296; }; }
const KINDS = ["base", "sink", "drawers", "wall", "tall"] as const;

function ai(r: () => number, hard: boolean): AiDesign {
  const unit = (): AiUnit => {
    const kind = KINDS[Math.floor(r() * KINDS.length)];
    const w = hard && r() < 0.2 ? 150 + Math.floor(r() * 1051) : [300, 400, 450, 500, 600, 800, 900, 1000][Math.floor(r() * 8)];
    return { kind: hard && r() < 0.03 ? ("oven" as never) : kind, w, ...(kind === "drawers" ? { drawers: 1 + Math.floor(r() * 5) } : {}) };
  };
  const shape = r() < 0.6 ? "L" : "line";
  const a = Math.round((1800 + r() * 3600) / 10) * 10 - (hard && r() < 0.3 ? Math.floor(r() * 7) : 0);
  const b = shape === "L" ? Math.round((1200 + r() * 2400) / 10) * 10 : 0;
  return { room: { a, b, shape }, wallA: Array.from({ length: 1 + Math.floor(r() * 7) }, unit), wallB: shape === "L" || (hard && r() < 0.1) ? Array.from({ length: Math.floor(r() * 5) }, unit) : [] };
}

/** The oracle: place the walls again plainly (floor level f, upper level w; a tall unit takes both), then fit. */
const depth = (u: AiUnit) => (u.kind === "wall" ? 320 : 560);
function place(us: AiUnit[], min: (u: AiUnit) => number = () => 0) {
  let f = 0, w = 0; const at: number[] = [];
  for (const u of us) {
    const m = min(u);
    if (u.kind === "tall") { const a = Math.max(f, w, m); at.push(a); f = w = a + u.w; }
    else if (u.kind === "wall") { const a = Math.max(w, m); at.push(a); w = a + u.w; } else { const a = Math.max(f, m); at.push(a); f = a + u.w; }
  }
  return { f, w, at };
}
function fits(x: AiDesign): boolean {
  const kinds = ["base", "sink", "drawers", "wall", "tall"];
  const all = [...x.wallA, ...(x.wallB ?? [])];
  if (all.some((u) => !kinds.includes(u.kind) || u.w < 150 || u.w > 1200)) return false;
  if ((x.wallB?.length ?? 0) > 0 && x.room.shape !== "L") return false;
  const A = place(x.wallA);
  if (A.f > x.room.a || A.w > x.room.a) return false;
  // the corner: a wall-B unit and a wall-A unit meet only when each stands within the other's depth of the corner,
  // so a B unit starts past every A unit sharing its level (tall = both levels) that starts within its depth
  const upper = (u: AiUnit) => u.kind === "wall" || u.kind === "tall", lower = (u: AiUnit) => u.kind !== "wall";
  const share = (p: AiUnit, q: AiUnit) => (upper(p) && upper(q)) || (lower(p) && lower(q));
  if (!(x.wallB ?? []).length) return true; // nothing stands on wall B
  const B = place(x.wallB ?? [], (u) => Math.max(0, ...x.wallA.filter((a, i) => share(a, u) && A.at[i] < depth(u)).map(depth)));
  return B.f <= x.room.b && B.w <= x.room.b;
}

function run(from: number, count: number) {
  let bad = 0, first = ""; const shapes = new Set<string>();
  for (let s = from; s < from + count; s++) {
    const r = rnd(s); const x = ai(r, s % 2 === 0);
    const got = fromAi(x);
    const ok = got.design !== null;
    if (got.design && designProblems(got.design).length) { bad++; first ||= `seed ${s}: accepted with problems`; }
    if (ok !== fits(x)) { bad++; first ||= `seed ${s}: engine ${ok} (${got.problems.slice(0, 2)}), oracle ${fits(x)} ${JSON.stringify(x)}`; }
    shapes.add(`${x.room.shape}|${x.wallA.map((u) => u.kind[0]).join("")}|${(x.wallB ?? []).map((u) => u.kind[0]).join("")}|${ok}`);
  }
  return { bad, first, share: shapes.size / count * 100 };
}

describe("studio layout", () => {
  it("the agreed example fits exactly", () => {
    const d = example();
    expect(designProblems(d)).toEqual([]);
    expect(freeOnWall(d, "A")).toBe(0); // 600 + 800 + 600 + 600 + 600 = 3,200
    expect(freeOnWall(d, "B")).toBe(2400 - 560 - 1800);
  });
  it("too long is said with the millimetres", () => {
    const r = fromAi({ room: { a: 3195, b: 0, shape: "line" }, wallA: [{ kind: "base", w: 600 }, { kind: "drawers", w: 800 }, { kind: "base", w: 600 }, { kind: "base", w: 600 }, { kind: "base", w: 600 }] });
    expect(r.design).toBeNull();
    expect(r.problems.join(" ")).toContain("past_the_wall_end by 5 mm");
  });
  it("2,500 AI answers every run agree with the oracle", () => {
    const r = run(1 + (Math.floor(Date.now() / 1000) % 10_000) * 2_500, 2_500);
    expect(r.first).toBe("");
    expect(r.share).toBeGreaterThanOrEqual(60);
  });
  it.skipIf(!(globalThis as unknown as { process?: { env: Record<string, string | undefined> } }).process?.env.STUDIO_FULL)("10,000 + held-out", () => {
    for (const [from, name] of [[1, "full"], [55_000_001, "held-out"]] as const) {
      const r = run(from, 10_000);
      console.log(`layout ${name}: ${10_000 - r.bad}/10000, different ${r.share.toFixed(1)}%`);
      expect(r.first).toBe("");
    }
  });
});
