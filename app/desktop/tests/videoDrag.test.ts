// VI1 drag timeline: dragPart, the one rule for moving a part with the mouse. 10,000 random cases + a held-out set
// (new seeds, run after the fix), each checked against what must always hold, and the exact expected numbers.
import { describe, expect, it } from "vitest";
import { dragPart, type Grip } from "../src/video";

function rng(seed: number) { let s = seed >>> 0; return () => { s = (s * 1664525 + 1013904223) >>> 0; return s / 2 ** 32; }; }
const r1 = (x: number) => Math.round(x * 10) / 10;

/** Random valid parts (sorted, ≥ 0.5 s, no overlap) inside a video of `dur` seconds; HARD shapes too:
 *  parts touching each other, parts touching 0 or the end, exactly 0.5 s, many tiny parts. */
function make(r: () => number) {
  const dur = r1(5 + r() * 600);
  const n = 1 + Math.floor(r() * 8);
  const parts: { from: number; to: number }[] = [];
  let at = r() < 0.2 ? 0 : r1(r() * 3);
  for (let k = 0; k < n && at + 0.5 <= dur; k++) {
    const len = r() < 0.15 ? 0.5 : r1(0.5 + r() * (dur - at - 0.5) / (n - k));
    const to = Math.min(r1(at + Math.max(len, 0.5)), dur);
    if (to - at < 0.5) break;
    parts.push({ from: at, to });
    at = r() < 0.25 ? to : r1(to + r() * 5);
  }
  if (r() < 0.15 && parts.length) parts[parts.length - 1].to = dur;
  return { dur, parts };
}

function expected(parts: { from: number; to: number }[], i: number, g: Grip, ds: number, dur: number) {
  const p = parts[i], lo = i ? parts[i - 1].to : 0, hi = i < parts.length - 1 ? parts[i + 1].from : dur;
  if (g === "from") return { from: Math.min(Math.max(r1(p.from + ds), lo), p.to - 0.5), to: p.to };
  if (g === "to") return { from: p.from, to: Math.max(Math.min(r1(p.to + ds), hi), p.from + 0.5) };
  const len = p.to - p.from, from = Math.min(Math.max(r1(p.from + ds), lo), hi - len);
  return { from, to: from + len };
}

function run(seed0: number, n: number) {
  let wrong = 0; const shapes = new Set<string>(); const bad: string[] = [];
  for (let c = 0; c < n; c++) {
    const r = rng(seed0 + c);
    const { dur, parts } = make(r);
    if (!parts.length) continue;
    const i = Math.floor(r() * parts.length);
    const g = (["from", "to", "move"] as Grip[])[Math.floor(r() * 3)];
    const ds = r() < 0.1 ? (r() < 0.5 ? -1e6 : 1e6) : (r() - 0.5) * (r() < 0.5 ? 4 : 200);
    const out = dragPart(parts, i, g, ds, dur);
    const e = expected(parts, i, g, ds, dur);
    shapes.add(`${g}|${parts.length > 1 ? "many" : "one"}|${Math.abs(ds) > 1000 ? "far" : "near"}|${i === 0 ? "first" : i === parts.length - 1 ? "last" : "mid"}`);
    let ok = out.length === parts.length && Math.abs(out[i].from - e.from) < 1e-6 && Math.abs(out[i].to - e.to) < 1e-6;
    out.forEach((q, k) => {
      if (k !== i && (q.from !== parts[k].from || q.to !== parts[k].to)) ok = false;
      if (q.to - q.from < 0.5 - 1e-6 || q.from < -1e-9 || q.to > dur + 1e-9) ok = false;
      if (k && q.from < out[k - 1].to - 1e-9) ok = false;
    });
    if (g === "move" && Math.abs((out[i].to - out[i].from) - (parts[i].to - parts[i].from)) > 1e-6) ok = false;
    if (!ok) { wrong++; if (bad.length < 3) bad.push(JSON.stringify({ dur, parts, i, g, ds, out })); }
  }
  return { wrong, shapes: shapes.size, bad };
}

describe("video drag timeline", () => {
  it("exact examples (the approved 45 s plan)", () => {
    const parts = [{ from: 12, to: 24 }, { from: 51, to: 66 }, { from: 100, to: 118 }];
    expect(dragPart(parts, 2, "to", -3, 180)[2]).toEqual({ from: 100, to: 115 });     // 12 + 15 + 15 = 42 s
    expect(dragPart(parts, 1, "move", -40, 180)[1]).toEqual({ from: 24, to: 39 });    // stops at part 1's end
    expect(dragPart(parts, 0, "from", 20, 180)[0]).toEqual({ from: 23.5, to: 24 });   // never shorter than 0.5 s
    expect(dragPart(parts, 2, "to", 999, 180)[2]).toEqual({ from: 100, to: 180 });    // stops at the end
    expect(dragPart(parts, 0, "from", NaN, 180)).toEqual(parts);
  });
  it("10,000 random drags: 0 wrong, every shape seen", () => {
    const r = run(1, 10_000);
    expect(r.bad).toEqual([]);
    expect(r.wrong).toBe(0);
    expect(r.shapes).toBe(24); // one part: first only (2 × 3); many: first/mid/last (2 × 3 × 3) = 6 + 18
  });
  it("held-out 2,500 (new seeds): 0 wrong", () => {
    const r = run(9_000_001, 2_500);
    expect(r.bad).toEqual([]);
    expect(r.wrong).toBe(0);
  });
});
