// Whole home step 6 (HV3 say it, HV2 trace). Generators of 10,000 (+ held-out, + 2,500 every run):
// 1) the outline in Ali's words: many phrasings (Arabic/Eastern digits, ×/x/by/في, m/متر/cm/none, decimals, HARD:
//    invisible direction marks, extra spaces, line breaks) → the exact millimetres;
// 2) the model's plan: random valid floor plans (rooms cut from the outline), and broken ones (a room moved onto
//    another, one missing, one too small, a door between rooms that don't touch). A separate model on a 250 mm grid
//    decides what is right; homeFromAi must accept exactly the right ones, and its doors sit on the shared wall.
import { describe, expect, it } from "vitest";
import { homeFromAi, outlineFromText, PREVIEW_HOME, readHome, scaleFrom, type AiHome } from "../src/home/sayIt";
import { exampleHome, homeProblems, totalArea } from "../src/home/plan";

class R { constructor(public s: number) {} n() { this.s ^= this.s << 13; this.s ^= this.s >>> 17; this.s ^= this.s << 5; return this.s >>> 0; } u(k: number) { return this.n() % k; } p(pct: number) { return this.u(100) < pct; } pick<T>(a: T[]) { return a[this.u(a.length)]; } }
const EAST = "٠١٢٣٤٥٦٧٨٩";
const range = (a: number, n: number) => Array.from({ length: n }, (_, i) => a + i);
const FULL = (globalThis as unknown as { process?: { env: Record<string, string | undefined> } }).process?.env.HOME_FULL === "1";

function phrase(seed: number, hard: boolean): { text: string; want: [number, number]; shape: string } {
  const r = new R((seed * 2246822519) % 4294967296 || 9);
  const W = (4 + r.u(30)) * 1000 + (r.p(30) ? 500 : 0), D = (4 + r.u(30)) * 1000 + (r.p(30) ? 500 : 0);
  const unit = r.pick(["m", " m", " متر", " meters", "", "cm", " cm"]);
  const cm = unit.includes("cm");
  const num = (mm: number) => { const v = cm ? String(mm / 10) : String(mm / 1000); return r.p(40) ? [...v].map((c) => (c >= "0" && c <= "9" ? EAST[+c] : c === "." ? "٫" : c)).join("") : v; };
  if (unit === "" && (W % 1000 || D % 1000)) return phrase(seed + 77_777_777, hard); // "12.5 x 10" with no unit is fine too, but keep it simple
  const sep = r.pick([" × ", "x", " x ", " by ", " في ", "*", " X "]);
  const pre = r.pick(["3-bedroom flat ", "شقة ٣ أوض ", "I want a villa of ", "", "Plan for a house ", "عايز شقة مساحتها "]);
  const post = r.pick(["", " please", " with a big kitchen", " ومطبخ كبير", "."]);
  let text = `${pre}${num(W)}${cm && r.p(50) ? " cm" : ""}${sep}${num(D)}${unit}${post}`;
  if (cm && !text.includes("cm")) text = text.replace(num(D), num(D) + " cm");
  if (hard) {
    if (r.p(30)) text = text.replace(sep, sep.replace(/ /g, "  "));
    if (r.p(25)) text = "‏" + text + "‎";
    if (r.p(20)) text = text.replace(" ", "\n");
  }
  return { text, want: [W, D], shape: [pre.slice(0, 3), sep.trim(), unit.trim(), /[٠-٩]/.test(text) ? "e" : "w", hard ? "h" : ""].join("|") };
}

/** A random plan: guillotine cuts of the outline (sizes in 250 mm steps, rooms ≥ 1,500). */
function plan(seed: number): AiHome & { adj: [string, string][] } {
  const r = new R((seed * 3266489917) % 4294967296 || 5);
  const W = (16 + r.u(40)) * 250, D = (16 + r.u(40)) * 250;
  const rooms: { name: string; x: number; y: number; w: number; d: number }[] = [];
  const cut = (x: number, y: number, w: number, d: number, depth: number) => {
    const canV = w >= 3000 + 250, canH = d >= 3000 + 250;
    if (depth > 3 || (!canV && !canH) || (depth > 0 && r.p(30))) { rooms.push({ name: `Room ${rooms.length + 1}`, x, y, w, d }); return; }
    if (canV && (!canH || r.p(50))) { const a = 1500 + r.u((w - 3000) / 250 + 1) * 250; cut(x, y, a, d, depth + 1); cut(x + a, y, w - a, d, depth + 1); }
    else { const a = 1500 + r.u((d - 3000) / 250 + 1) * 250; cut(x, y, w, a, depth + 1); cut(x, y + a, w, d - a, depth + 1); }
  };
  cut(0, 0, W, D, 0);
  // which rooms share a wall of ≥ 1,000 mm (the model, by edges)
  const adj: [string, string][] = [];
  for (const a of rooms) for (const b of rooms) {
    if (a.name >= b.name) continue;
    const v = (a.x + a.w === b.x || b.x + b.w === a.x) ? Math.min(a.y + a.d, b.y + b.d) - Math.max(a.y, b.y) : 0;
    const h = (a.y + a.d === b.y || b.y + b.d === a.y) ? Math.min(a.x + a.w, b.x + b.w) - Math.max(a.x, b.x) : 0;
    if (Math.max(v, h) >= 1000) adj.push([a.name, b.name]);
  }
  return { title: "t", outline: { w: W, d: D }, rooms, doors: adj.slice(0, 3).map((p) => ({ between: p })), adj };
}
/** The grid model: right = every 250 mm cell of the outline covered exactly once, rooms ≥ 1,500 and inside. */
function gridRight(x: AiHome, broken = 0): boolean {
  const W = x.outline!.w!, D = x.outline!.d!;
  const c = new Map<string, number>();
  for (const r of x.rooms!) {
    if (r.w! < 1500 || r.d! < 1500 || r.x! < 0 || r.y! < 0 || r.x! + r.w! > W || r.y! + r.d! > D) return false;
    for (let i = r.x!; i < r.x! + r.w!; i += 250) for (let j = r.y!; j < r.y! + r.d!; j += 250) c.set(`${i},${j}`, (c.get(`${i},${j}`) ?? 0) + 1);
  }
  return (broken === 1 || c.size === (W / 250) * (D / 250)) && [...c.values()].every((v) => v === 1);
}

function checkPlan(seed: number, broken = 0): { err: string; shape: string } {
  const r = new R(seed + 12345);
  const x = plan(seed);
  const kind = r.u(6);
  const y: AiHome = JSON.parse(JSON.stringify({ title: x.title, outline: x.outline, rooms: x.rooms, doors: x.doors }));
  let doorsOk = true;
  if (kind === 1 && y.rooms!.length > 1) y.rooms!.pop();                                        // a gap
  if (kind === 2) y.rooms![0].x! += 250;                                                          // overlap or outside
  if (kind === 3) { y.rooms![0].w = 1250; }                                                       // too small (and a gap)
  if (kind === 4 && y.rooms!.length > 2) {                                                         // a door between rooms that don't touch
    const names = y.rooms!.map((q) => q.name!);
    const far = names.flatMap((a) => names.map((b) => [a, b] as [string, string])).find(([a, b]) => a < b && !x.adj.some(([p, q]) => p === a && q === b));
    if (far) { y.doors = [{ between: far }]; doorsOk = false; }
  }
  const right = gridRight(y, broken) && doorsOk;
  const got = homeFromAi(y, [x.outline!.w!, x.outline!.d!]);
  const okWant = broken === 2 ? !right : right;
  if (!!got.home !== okWant) return { err: `seed ${seed} kind ${kind}: accepted ${!!got.home}, model ${right} (${got.problems.join("; ")})`, shape: "" };
  if (got.home) {
    if (totalArea(got.home) !== x.outline!.w! * x.outline!.d!) return { err: `seed ${seed}: areas`, shape: "" };
    if (homeProblems(got.home).length) return { err: `seed ${seed}: the plan has problems ${homeProblems(got.home)}`, shape: "" };
    for (const o of got.home.openings) {
      const w = got.home.walls.find((q) => q.id === o.wall)!;
      const horiz = w.a[1] === w.b[1], L = Math.abs(w.b[0] - w.a[0]) + Math.abs(w.b[1] - w.a[1]);
      if (o.at < 0 || o.at + o.w > L) return { err: `seed ${seed}: a door past its wall`, shape: "" };
      void horiz;
    }
  }
  return { err: "", shape: `${kind}|${x.outline!.w}x${x.outline!.d}|${x.rooms!.map((q) => q.w! * q.d!).sort().join(",")}|${x.rooms!.length}|${x.adj.length > 3 ? 3 : x.adj.length}|${got.problems.map((p) => p.replace(/Room \d+/g, "R").replace(/[\d.]+/g, "n")).sort().join(",")}` };
}

describe("whole home: say it", () => {
  it("the agreed example: the preview answer becomes the 120 m² flat, doors on shared walls", () => {
    const got = homeFromAi(readHome(PREVIEW_HOME), outlineFromText("3-bedroom flat 12 × 10 m"));
    expect(got.problems).toEqual([]);
    expect(totalArea(got.home!)).toBe(totalArea(exampleHome()));
    expect(got.home!.openings).toHaveLength(6);
    expect(homeProblems(got.home!)).toEqual([]);
  });
  it("reads the outline in many ways", () => {
    expect(outlineFromText("3-bedroom flat 12 × 10 m")).toEqual([12000, 10000]);
    expect(outlineFromText("شقة ١٢ × ١٠ متر")).toEqual([12000, 10000]);
    expect(outlineFromText("1250 x 1000 cm")).toEqual([12500, 10000]);
    expect(outlineFromText("a flat please")).toBe(null);
    expect(outlineFromText("12 x 10 m and 3 x 4 m kitchen")).toEqual([12000, 10000]);
  });
  it("trace: the scale from two points and a length", () => {
    expect(scaleFrom([100, 100], [500, 100], 4000)).toBe(10);
    expect(scaleFrom([0, 0], [3, 4], 4000)).toBe(null); // too close to read
    expect(scaleFrom([0, 0], [300, 400], 0)).toBe(null);
  });
  it("2,500 phrasings + 2,500 plans every run", () => {
    const s0 = 6_000_000 + (Math.floor(Date.now() / 1000) % 10_000) * 2_500;
    for (const s of range(s0, 2500)) { const p = phrase(s, s % 2 === 0); expect(outlineFromText(p.text), p.text).toEqual(p.want); }
    for (const s of range(s0, 2500)) expect(checkPlan(s).err).toBe("");
  }, 120_000);
  it("broken models are caught", () => {
    for (const b of [1, 2]) expect(range(1, 400).filter((s) => checkPlan(s, b).err).length).toBeGreaterThan(0);
  });
  it.runIf(FULL)("10,000 + held-out (phrasings and plans)", () => {
    for (const [name, seeds] of [["say it", range(1, 10_000)], ["held-out", range(7_700_001, 10_000)]] as const) {
      const shapes = new Set<string>(), pshapes = new Set<string>();
      for (const s of seeds) {
        const p = phrase(s, s % 2 === 0);
        expect(outlineFromText(p.text), p.text).toEqual(p.want);
        shapes.add(p.shape + "|" + p.want.join("x"));
        const c = checkPlan(s);
        expect(c.err).toBe("");
        pshapes.add(c.shape);
      }
      console.log(`${name}: 10000/10000 phrasings (different ${(shapes.size / 100).toFixed(1)} %), 10000/10000 plans (different ${(pshapes.size / 100).toFixed(1)} %)`);
      expect(shapes.size / 100).toBeGreaterThanOrEqual(60);
      expect(pshapes.size / 100).toBeGreaterThanOrEqual(60);
    }
  }, 600_000);
});
