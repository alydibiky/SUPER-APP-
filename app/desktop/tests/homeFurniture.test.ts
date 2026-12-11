// Whole home step 2 (HE3): furniture checks and the home's cutting list.
// A generator of 10,000 rooms with furniture (+ a held-out seed, + 2,500 every run): rectangles and L-shapes, pieces
// of every kind, turned, touching walls and each other exactly (HARD), doors on any wall. An independent model on a
// 25 mm grid (every number in the generator is a multiple of 25) says what is inside, what overlaps, what is in a
// door's swing and what goes into a wall; it must match homeFurnProblems exactly. Then the parts: whole mm, the
// sections fill the width, the platform fills the bed, every part is placed on a sheet once. Broken models are caught.
import { describe, expect, it } from "vitest";
import { BOARD, BOUGHT, exampleFurniture, footprint, furnParts, furnProblems, homeCut, homeFurnProblems, LIMITS, unitsOf, type Furn, type FurnKind } from "../src/home/furniture";
import { exampleHome, homeProblems, wallsOf, type Home, type Pt, type Room } from "../src/home/plan";
import { nest, nestProblems } from "../src/studio/nest";
import { material } from "../src/studio/units";

class R { constructor(public s: number) {} n() { this.s ^= this.s << 13; this.s ^= this.s >>> 17; this.s ^= this.s << 5; return (this.s >>> 0); } u(k: number) { return this.n() % k; } p(pct: number) { return this.u(100) < pct; } pick<T>(a: T[]) { return a[this.u(a.length)]; } }
const G = 25;
const q = (v: number) => Math.round(v / G) * G;

/** The model: cells of 25 mm (by their centres). */
function cells(r: number[]): string[] { const out: string[] = []; for (let x = r[0]; x < r[2]; x += G) for (let y = r[1]; y < r[3]; y += G) out.push(`${x},${y}`); return out; }
function inPoly(cx: number, cy: number, p: Pt[]): boolean { let c = false; for (let i = 0, j = p.length - 1; i < p.length; j = i++) { const [xi, yi] = p[i], [xj, yj] = p[j]; if ((yi > cy) !== (yj > cy) && cx < ((xj - xi) * (cy - yi)) / (yj - yi) + xi) c = !c; } return c; }

function makeCase(seed: number, hard: boolean) {
  const r = new R(seed * 2654435761 % 4294967296 || 1);
  const W = q(2500 + r.u(5000)), D = q(2500 + r.u(5000));
  let poly: Pt[] = [[0, 0], [W, 0], [W, D], [0, D]];
  let shape = "rect";
  if (r.p(35)) { const cx = q(W * (0.4 + r.u(30) / 100)), cy = q(D * (0.4 + r.u(30) / 100)); poly = [[0, 0], [W, 0], [W, cy], [cx, cy], [cx, D], [0, D]]; shape = "L"; }
  const room: Room = { id: "r1", name: "Room", poly };
  const walls = wallsOf([room], 150);
  const home: Home = { title: "t", rooms: [room], walls, openings: [] };
  const wl = r.pick(walls);
  const L = Math.abs(wl.b[0] - wl.a[0]) + Math.abs(wl.b[1] - wl.a[1]);
  if (L >= 1000) { const dw = r.pick([700, 800, 900]); home.openings.push({ id: "d1", wall: wl.id, kind: "door", at: q(r.u(Math.max(1, L - dw))), w: dw, h: 2100, sill: 0 }); }
  const fs: Furn[] = [];
  const k = 1 + r.u(hard ? 6 : 4);
  for (let i = 0; i < k; i++) {
    const kind: FurnKind = r.pick([...BOARD, ...BOUGHT]);
    const Lm = LIMITS[kind];
    const pickIn = (a: [number, number]) => q(a[0] + r.u(a[1] - a[0] + 1));
    const clampQ = (v: number, a: [number, number]) => Math.min(Math.floor(a[1] / G) * G, Math.max(Math.ceil(a[0] / G) * G, v));
    const f: Furn = { id: `f${i + 1}`, room: "r1", kind, name: kind, x: 0, y: 0, rot: r.pick([0, 90, 180, 270] as const), w: clampQ(pickIn(Lm.w), Lm.w), d: clampQ(pickIn(Lm.d), Lm.d), h: clampQ(pickIn(Lm.h), Lm.h), carcass: r.pick(["white18", "grey18"]), front: r.pick(["oak18", "whiteglossmdf"]), handle: "bar160", n: Lm.n ? Lm.n[0] + r.u(Lm.n[1] - Lm.n[0] + 1) : 0 };
    // sections wide enough (the model of what a right wardrobe is: ≤ 1,200 mm each)
    if ((kind === "wardrobe" || kind === "tv") && hard && r.p(10)) f.n = 1; else if (kind === "wardrobe" || kind === "tv") f.n = Math.max(f.n, Math.ceil(f.w / 1200));
    const [x0, y0, x1, y1] = [0, 0, ...footprint({ ...f, x: 0, y: 0 }).slice(2)];
    void x0; void y0;
    // place: against a wall face (75 mm in), touching another piece, or anywhere (sometimes partly outside)
    const mode = r.u(4);
    if (mode === 0) { f.x = 75; f.y = q(75 + r.u(Math.max(1, D - y1))); }
    else if (mode === 1 && fs.length) { const o = r.pick(fs); const fp = footprint(o); f.x = fp[2]; f.y = fp[1]; }
    else { f.x = q(r.u(W)) - (hard && r.p(20) ? 75 : 0); f.y = q(r.u(D)); }
    void x1;
    fs.push(f);
  }
  return { home, fs, shape };
}

/** What must be true, from the grid model alone. */
function model(home: Home, fs: Furn[], broken = 0): string[] {
  const room = home.rooms[0];
  const p: string[] = [];
  const own = (f: Furn) => cells(footprint(f));
  const wallCells = new Map<string, Set<string>>();
  for (const w of home.walls) { const h = w.t / 2; wallCells.set(w.id, new Set(cells([Math.min(w.a[0], w.b[0]) - h, Math.min(w.a[1], w.b[1]) - h, Math.max(w.a[0], w.b[0]) + h, Math.max(w.a[1], w.b[1]) + h]))); }
  const swing = new Set<string>();
  for (const o of home.openings) {
    const w = home.walls.find((x) => x.id === o.wall)!;
    const horiz = w.a[1] === w.b[1];
    const s = Math.sign(horiz ? w.b[0] - w.a[0] : w.b[1] - w.a[1]);
    const a0 = (horiz ? w.a[0] : w.a[1]) + s * o.at, a1 = a0 + s * o.w;
    const lo = Math.min(a0, a1), hi = Math.max(a0, a1), c = horiz ? w.a[1] : w.a[0], reach = w.t / 2 + o.w;
    for (const cl of cells(horiz ? [lo, c - reach, hi, c + reach] : [c - reach, lo, c + reach, hi])) swing.add(cl);
  }
  for (const f of fs) {
    p.push(...furnProblems(f));
    const cs = own(f);
    if (!cs.every((c) => { const [x, y] = c.split(",").map(Number); return inPoly(x + G / 2, y + G / 2, room.poly); })) p.push(`${f.id}: outside_${room.name}`);
    const wall = home.walls.find((w) => (w.a[0] === w.b[0] || w.a[1] === w.b[1]) && cs.some((c) => wallCells.get(w.id)!.has(c)));
    if (wall && broken !== 1) p.push(`${f.id}: into_wall_${wall.id}`);
    if (home.openings.length && cs.some((c) => swing.has(c)) && broken !== 2) p.push(`${f.id}: in_the_swing_of_d1`);
  }
  for (let i = 0; i < fs.length; i++) for (let j = i + 1; j < fs.length; j++) { const b = new Set(own(fs[j])); if (own(fs[i]).some((c) => b.has(c))) p.push(`${fs[i].id} and ${fs[j].id} overlap`); }
  return [...new Set(p)];
}

/** The parts' own truths (not the formulas again). */
function partsRight(f: Furn): string | null {
  const ps = furnParts(f);
  if (BOUGHT.includes(f.kind as never)) return ps.length ? "bought thing has parts" : null;
  if (!ps.every((x) => Number.isInteger(x.l) && Number.isInteger(x.w) && x.l > 0 && x.w > 0 && x.unit.startsWith(f.id))) return "part sizes";
  const t = material(f.carcass).t;
  if (f.kind === "wardrobe" || f.kind === "tv") {
    const us = unitsOf(f);
    if (us.length !== f.n || us.reduce((s, u) => s + u.w, 0) !== f.w) return "sections don't fill the width";
    if (ps.filter((x) => x.name === "Side").length !== 2 * f.n) return "sides";
  }
  if (f.kind === "bed") {
    const pl = ps.filter((x) => x.name === "Platform");
    if (pl.reduce((s, x) => s + x.w, 0) !== f.d - 2 * t || pl.some((x) => x.l !== f.w - 2 * t || x.w > 1000)) return "platform";
  }
  if (f.kind === "bookcase" && ps.filter((x) => x.name === "Shelf").length !== f.n) return "shelves";
  return null;
}

function run(seeds: number[], broken = 0) {
  let pass = 0, first = "";
  const shapes = new Set<string>();
  for (const s of seeds) {
    const { home, fs, shape } = makeCase(s, s % 2 === 0);
    const got = homeFurnProblems(home, fs).sort(), want = model(home, fs, broken).sort();
    let bad = JSON.stringify(got) !== JSON.stringify(want) ? `seed ${s}: got ${JSON.stringify(got)} want ${JSON.stringify(want)}` : "";
    if (!bad) for (const f of fs) { const e = partsRight(f); if (e) { bad = `seed ${s} ${f.kind}: ${e}`; break; } }
    if (!bad && got.length === 0) { const c = homeCut(fs); const n = nest(c.parts); const np = nestProblems(c.parts, n, true); if (np.length) bad = `seed ${s}: nest ${np.join()}`; }
    if (bad) { first ||= bad; continue; }
    pass++;
    shapes.add(shape + "|" + fs.map((f) => f.kind + f.rot).join(",") + "|" + got.map((g) => g.replace(/f\d+/g, "f").replace(/_w\d+/, "")).join(","));
  }
  return { pass, total: seeds.length, share: (shapes.size * 100) / seeds.length, first };
}
const range = (a: number, n: number) => Array.from({ length: n }, (_, i) => a + i);
const FULL = (globalThis as unknown as { process?: { env: Record<string, string | undefined> } }).process?.env.HOME_FULL === "1";

describe("whole home: furniture", () => {
  it("the agreed example is right: 5 pieces, no problems, one cutting list", () => {
    const h = exampleHome(), fs = exampleFurniture();
    expect(homeProblems(h)).toEqual([]);
    expect(homeFurnProblems(h, fs)).toEqual([]);
    const c = homeCut(fs);
    expect(c.bought).toEqual([{ id: "f4", name: "Sofa", kind: "sofa", size: "2200 × 900 × 850" }]);
    expect(nestProblems(c.parts, nest(c.parts), true)).toEqual([]);
    expect(c.hardware.hinges).toBe(2 * 2 * 4 + 2 * 2); // wardrobe: 2 sections × 2 doors × 4 hinges (2,397 mm doors); TV: its 900 mm door section has 2 doors × 2
  });
  it("catches each kind of mistake with its words", () => {
    const h = exampleHome();
    const [bed] = exampleFurniture();
    expect(homeFurnProblems(h, [{ ...bed, x: 4400 }])).toContain("f1: outside_Bedroom 2");
    expect(homeFurnProblems(h, [{ ...bed, x: 4480 }])).toContain("f1: into_wall_" + h.walls.find((w) => w.a[0] === 4500 && w.b[0] === 4500 && Math.min(w.a[1], w.b[1]) === 5000)!.id);
    expect(homeFurnProblems(h, [{ ...bed, w: 900 }])).toContain("f1: width_936_2036");
    expect(homeFurnProblems(h, [bed, { ...bed, id: "f9", x: bed.x + 100 }])).toContain("f1 and f9 overlap");
    expect(homeFurnProblems(h, [bed, { ...bed, id: "f9", x: bed.x + bed.w, w: 936 }]).some((p) => p.includes("overlap"))).toBe(false); // touching is fine
  });
  it("2,500 random homes every run", () => {
    const s0 = 7_000_000 + (Math.floor(Date.now() / 1000) % 10_000) * 2_500;
    const r = run(range(s0, 2500));
    expect(r.first).toBe("");
  }, 120_000);
  it("broken models are caught", () => {
    for (const b of [1, 2]) expect(run(range(1, 1000), b).pass).toBeLessThan(1000);
  }, 120_000);
  it.runIf(FULL)("10,000 + held-out", () => {
    for (const [name, seeds] of [["home furniture", range(1, 10_000)], ["held-out", range(8_800_001, 10_000)]] as const) {
      const r = run(seeds);
      console.log(`${name}: ${r.pass}/${r.total}, different ${r.share.toFixed(1)} %`);
      expect(r.first).toBe("");
      expect(r.share).toBeGreaterThanOrEqual(60);
    }
  }, 600_000);
});
