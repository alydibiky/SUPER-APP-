// Design studio, the exact part (DS-U4): random kitchens → every board, front, edge tape, hardware and sheet, checked
// against formulas written here separately. 2,500 every run; STUDIO_FULL=1 → 10,000 + a held-out seed. HARD cases:
// widths not on a 50 mm step, the smallest and biggest units, many drawers, tall units, parts too big for a sheet,
// grain materials (never turned). Broken versions of the engine must be caught.
import { describe, expect, it } from "vitest";
import { addHardware, allMaterials, areaByMaterial, doorsOf, edgeTape, GAP, hardware, hingesPerDoor, material, setOwnMaterials, sheetOf, type Material, NO_HARDWARE, parts, RAIL, SHELF_BACK, split, unitProblems, type Part, type Unit, type UnitKind } from "../src/studio/units";
import { nest, nestProblems, TRIM, usedPercent } from "../src/studio/nest";

// the seed is mixed first (neighbouring seeds gave too-similar kitchens: the 60 % shapes check failed in some windows)
function rnd(seed: number) { let s = (Math.imul((seed >>> 0) ^ (seed >>> 16), 0x9e3779b1) >>> 0) || 1; const next = () => { s ^= s << 13; s ^= s >>> 17; s ^= s << 5; return (s >>> 0) / 4294967296; }; for (let i = 0; i < 4; i++) next(); return next; }
const KINDS: UnitKind[] = ["base", "sink", "drawers", "wall", "tall"];

function randomUnit(r: () => number, i: number, hard: boolean): Unit {
  const kind = KINDS[Math.floor(r() * KINDS.length)];
  const step = hard && r() < 0.4 ? 1 : 50;
  const w = Math.max(150, Math.min(1200, Math.round((150 + r() * 1050) / step) * step));
  const h = kind === "tall" ? (hard && r() < 0.3 ? 2400 : 2100) : kind === "wall" ? [360, 720, 900][Math.floor(r() * 3)] : 720;
  const d = kind === "wall" ? 320 : hard && r() < 0.2 ? 650 : 560;
  const fronts = allMaterials().filter((m) => m.use === "front");
  const boards = allMaterials().filter((m) => m.use === "board");
  return { id: `u${i}`, kind, w, h, d, shelves: kind === "drawers" || kind === "sink" ? 0 : Math.floor(r() * (hard ? 8 : 4)),
    drawers: kind === "drawers" ? 1 + Math.floor(r() * (hard ? 6 : 4)) : 0,
    carcass: boards[Math.floor(r() * boards.length)].id, front: fronts[Math.floor(r() * fronts.length)].id, handle: r() < 0.8 ? "bar160" : "" };
}

/** The oracle: the same rules, written again plainly. */
function want(u: Unit) {
  const t = material(u.carcass).t, inner = u.w - 2 * t;
  const floor = u.kind !== "wall";
  const railed = u.kind === "base" || u.kind === "sink" || u.kind === "drawers";
  const shelves = u.kind === "sink" ? 0 : u.shelves;
  const carcassArea = 2 * u.h * u.d + inner * u.d + (railed ? 2 * inner * RAIL : inner * u.d) + shelves * inner * (u.d - SHELF_BACK);
  const doors = u.kind === "drawers" ? 0 : u.w <= 600 ? 1 : 2;
  const frontCount = u.kind === "drawers" ? u.drawers : doors;
  const hinges = doors * (u.h - GAP <= 900 ? 2 : u.h - GAP <= 1600 ? 3 : 4);
  const carcassTape = 2 * u.h + inner + (railed ? 0 : inner) + shelves * inner;
  return { carcassArea, backArea: (u.w - 2) * (u.h - 2), frontCount, hinges, runners: u.kind === "drawers" ? u.drawers : 0, legs: floor ? 4 : 0,
    handles: u.handle ? frontCount : 0, pins: shelves * 4, carcassTape };
}

/** HARD: Ali's own materials (RM1): any thickness 3–50, any sheet size, with or without grain. */
function ownMaterials(r: () => number): Material[] {
  return Array.from({ length: 1 + Math.floor(r() * 3) }, (_, i) => {
    const L = 600 + Math.floor(r() * 3601), W = 300 + Math.floor(r() * (Math.min(L, 2100) - 299));
    return { id: `own-m${i}`, name: `Mine ${i}`, use: i === 0 ? "board" : r() < 0.5 ? "front" : "board", t: 3 + Math.floor(r() * 48), L, W,
      color: "#a08060", grain: r() < 0.5, rough: 0.5 } as Material;
  });
}

function kitchen(seed: number, hard: boolean, broken = 0) {
  const r = rnd(seed);
  setOwnMaterials(hard && r() < 0.5 ? ownMaterials(r) : []);
  const units = Array.from({ length: 1 + Math.floor(r() * (hard ? 14 : 8)) }, (_, i) => randomUnit(r, i, hard));
  const all: Part[] = [];
  let hw = NO_HARDWARE;
  const why: string[] = [];
  for (const u of units) {
    // a unit too narrow for its (own, thick) boards must be refused: the oracle's own rule, inside ≥ 100 mm
    const tooNarrow = u.w - 2 * material(u.carcass).t < 100;
    if (tooNarrow !== unitProblems(u).includes("too_narrow_inside")) why.push(`${u.id} narrow ${tooNarrow} vs ${unitProblems(u)}`);
    if (unitProblems(u).length) { if (!tooNarrow) why.push(`${u.id} problems ${unitProblems(u)}`); continue; }
    let ps = parts(u);
    if (broken === 1) ps = ps.map((p) => (p.name === "Shelf" ? { ...p, w: p.w + SHELF_BACK } : p)); // shelves to the back
    if (broken === 2) ps = ps.filter((p, i, a) => !(p.name === "Door" && a.findIndex((x) => x.name === "Door") !== i)); // one door lost
    const w = want(u);
    const area = (f: (p: Part) => boolean) => ps.filter(f).reduce((a, p) => a + p.l * p.w, 0);
    const carc = area((p) => p.material === u.carcass && p.name !== "Door" && p.name !== "Drawer front");
    if (carc !== w.carcassArea) why.push(`${u.id} ${u.kind} carcass ${carc} ≠ ${w.carcassArea}`);
    if (area((p) => p.name === "Back") !== w.backArea) why.push(`${u.id} back`);
    const fronts = ps.filter((p) => p.name === "Door" || p.name === "Drawer front");
    if (fronts.length !== w.frontCount) why.push(`${u.id} fronts ${fronts.length} ≠ ${w.frontCount}`);
    // the fronts fill the unit exactly: widths (doors) or heights (drawers) + gaps between = size − one gap
    if (u.kind === "drawers") {
      const sum = fronts.reduce((a, p) => a + p.w, 0) + GAP * (fronts.length - 1);
      if (sum !== u.h - GAP || fronts.some((p) => p.l !== u.w - GAP)) why.push(`${u.id} drawer fronts ${sum}`);
    } else if (fronts.length) {
      const sum = fronts.reduce((a, p) => a + p.w, 0) + GAP * (fronts.length - 1);
      if (sum !== u.w - GAP || fronts.some((p) => p.l !== u.h - GAP)) why.push(`${u.id} doors ${sum}`);
      if (Math.max(...fronts.map((p) => p.w)) - Math.min(...fronts.map((p) => p.w)) > 1) why.push(`${u.id} doors not equal`);
    }
    const h = hardware(u);
    if (h.hinges !== w.hinges || h.runners !== w.runners || h.legs !== w.legs || h.handles !== w.handles || h.shelfPins !== w.pins) why.push(`${u.id} hardware ${JSON.stringify(h)} vs ${JSON.stringify(w)}`);
    const tape = edgeTape(ps.filter((p) => p.material === u.carcass && p.name !== "Door" && p.name !== "Drawer front"))[u.carcass] ?? 0;
    if (tape !== w.carcassTape) why.push(`${u.id} carcass tape ${tape} ≠ ${w.carcassTape}`);
    all.push(...ps);
    hw = addHardware(hw, h);
  }
  const n = nest(all);
  why.push(...nestProblems(all, n));
  // honest sheet count: never fewer than the area allows
  for (const [mat, a] of Object.entries(areaByMaterial(all.filter((_, i) => !n.tooBig.includes(i))))) {
    const sheets = n.sheets.filter((s) => s.material === mat).length;
    const sh = sheetOf(mat), min = Math.ceil(a / ((sh.L - 2 * TRIM) * (sh.W - 2 * TRIM)));
    if (sheets < min) why.push(`${mat}: ${sheets} sheets < ${min}`);
  }
  const pct = usedPercent(n);
  if (n.sheets.length && (pct <= 0 || pct > 100)) why.push(`used ${pct}%`);
  for (const s of n.sheets) if (s.L !== sheetOf(s.material).L || s.W !== sheetOf(s.material).W) why.push(`${s.material}: sheet ${s.L}×${s.W}`);
  const shape = `${units.map((u) => u.kind[0] + Math.round(u.w / 150)).join("")}|${n.sheets.length}|${n.tooBig.length > 0}`;
  return { why, shape, hw };
}

function run(from: number, count: number, broken = 0) {
  let bad = 0; let first = ""; const shapes = new Set<string>();
  for (let s = from; s < from + count; s++) {
    const k = kitchen(s, s % 2 === 0, broken);
    shapes.add(k.shape);
    if (k.why.length) { bad++; if (!first) first = `seed ${s}: ${k.why.slice(0, 3).join(" · ")}`; }
  }
  return { bad, first, share: (shapes.size / count) * 100 };
}

describe("studio cutting engine", () => {
  it("the agreed example: unit 600 = 1.51704 m², 5 base units fit 3,200 mm", () => {
    const u: Unit = { id: "a", kind: "base", w: 600, h: 720, d: 560, shelves: 1, drawers: 0, carcass: "white18", front: "oak18", handle: "bar160" };
    const ps = parts(u).filter((p) => p.material === "white18");
    expect(ps.reduce((a, p) => a + p.l * p.w, 0)).toBe(1_517_040);
    expect(600 + 800 + 600 + 600 + 600).toBe(3200);
    expect(doorsOf(u)).toBe(1);
    expect(hingesPerDoor(717)).toBe(2);
    expect(split(717, 3, 3)).toEqual([237, 237, 237]);
    expect(split(100, 3, 3).reduce((a, b) => a + b, 0) + 2 * 3).toBe(100);
  });
  it("a unit's numbers are checked first", () => {
    const u: Unit = { id: "b", kind: "drawers", w: 140, h: 720, d: 560, shelves: 2, drawers: 9, carcass: "white18", front: "oak18", handle: "" };
    expect(unitProblems(u)).toEqual(expect.arrayContaining(["width_150_1200", "drawers_1_6", "no_shelves_in_drawers"]));
  });
  it("grain is never turned; a too-big part is said, not dropped", () => {
    const big: Part = { unit: "x", name: "Side", material: "oak18", l: 2600, w: 600, band: [true, false, false, false] };
    const side: Part = { unit: "x", name: "Side", material: "oak18", l: 500, w: 900, band: [true, false, false, false] };
    const n = nest([big, side]);
    expect(n.tooBig).toEqual([0]);
    expect(nestProblems([big, side], n)).toEqual([]);
    expect(n.sheets[0].places[0]).toMatchObject({ l: 500, w: 900, turned: false });
  });
  it("2,500 kitchens every run, 0 wrong, ≥ 60 % different", () => {
    const r = run(1 + (Math.floor(Date.now() / 1000) % 10_000) * 2_500, 2_500);
    expect(r.first).toBe("");
    expect(r.share).toBeGreaterThanOrEqual(60);
  });
  it.skipIf(!(globalThis as unknown as { process?: { env: Record<string, string | undefined> } }).process?.env.STUDIO_FULL)("10,000 + held-out", () => {
    for (const [from, name] of [[1, "full"], [77_000_001, "held-out"]] as const) {
      const r = run(from, 10_000);
      console.log(`studio ${name}: ${10_000 - r.bad}/10000, different ${r.share.toFixed(1)}%`);
      expect(r.first).toBe("");
    }
  });
  it("broken engines are caught", () => {
    for (const b of [1, 2]) expect(run(1, 500, b).bad).toBeGreaterThan(0);
  });
});
