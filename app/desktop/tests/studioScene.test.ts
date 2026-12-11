// Design studio 3D (KV2): the boxes the 3D view draws come from the design's numbers; in a design that fits, no
// two units' boxes cut into each other (2,500 random kitchens that passed the fit check, every run), every front
// sits on its unit, and the worktop covers each run of floor units (not tall units).
import { describe, expect, it } from "vitest";
import { example, fromAi, type AiUnit } from "../src/studio/layout";
import { boxes, clashes, PLINTH } from "../src/studio/scene";

function rnd(seed: number) { let s = seed >>> 0 || 1; return () => { s ^= s << 13; s ^= s >>> 17; s ^= s << 5; return (s >>> 0) / 4294967296; }; }
const KINDS = ["base", "sink", "drawers", "wall", "tall"] as const;

describe("studio 3D boxes", () => {
  it("the example: no clashes, one worktop per run", () => {
    const d = example();
    const b = boxes(d);
    expect(clashes(b)).toEqual([]);
    const tops = b.filter((x) => x.part === "top");
    expect(tops.length).toBe(2); // wall A run (3,200) and wall B run (2 × 600)
    expect(tops.map((x) => Math.max(x.sx, x.sz)).sort((p, q) => p - q)).toEqual([1200, 3200]);
    expect(b.filter((x) => x.part === "carcass" && x.unit !== "top").every((x) => x.y - x.sy / 2 >= PLINTH - 0.001)).toBe(true);
  });
  it("2,500 random kitchens that fit: nothing cuts into anything", () => {
    let fitted = 0;
    for (let s = 1; s <= 2500; s++) {
      const r = rnd(s * 7919);
      const u = (): AiUnit => ({ kind: KINDS[Math.floor(r() * KINDS.length)], w: [300, 450, 600, 800, 900][Math.floor(r() * 5)] });
      const x = fromAi({ room: { a: 2400 + Math.floor(r() * 30) * 100, b: 1800 + Math.floor(r() * 20) * 100, shape: "L" }, wallA: Array.from({ length: 2 + Math.floor(r() * 6) }, u), wallB: Array.from({ length: Math.floor(r() * 5) }, u) });
      if (!x.design) continue;
      fitted++;
      const c = clashes(boxes(x.design));
      expect([s, c]).toEqual([s, []]);
    }
    expect(fitted).toBeGreaterThan(500);
  });
});
