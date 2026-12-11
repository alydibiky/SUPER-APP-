// Whole home step 3 (HE2, HR2, HR3): the home in 3D, by code. A generator of 10,000 homes (+ held-out, + 2,500 every
// run): rooms (rectangles and L-shapes), doors and windows anywhere on walls (HARD: at a wall's very end, sill 0,
// tall windows past the ceiling), furniture. Checked against separate models: the wall pieces cover the wall exactly
// minus the holes (whole mm², no overlap), a door leaf is the door's width and turns to its own side, floors add up
// to the room's area, a door is blocked only by furniture on its side, and where you may stand when walking.
import { describe, expect, it } from "vitest";
import { exampleFurniture, footprint, type Furn } from "../src/home/furniture";
import { canStand, doorBlockedBy, floorRects, homeBoxes, leaf, roomCamera, side, walkFacing, walkStart, wallPieces, WALL_H } from "../src/home/geometry3d";
import { areaMm2, exampleHome, len, wallsOf, type Home, type Opening, type Pt, type Room } from "../src/home/plan";

class R { constructor(public s: number) {} n() { this.s ^= this.s << 13; this.s ^= this.s >>> 17; this.s ^= this.s << 5; return this.s >>> 0; } u(k: number) { return this.n() % k; } p(pct: number) { return this.u(100) < pct; } pick<T>(a: T[]) { return a[this.u(a.length)]; } }
const G = 25, q = (v: number) => Math.round(v / G) * G;

function makeHome(seed: number, hard: boolean): { h: Home; shape: string } {
  const r = new R((seed * 2654435761) % 4294967296 || 7);
  const W = q(3000 + r.u(6000)), D = q(3000 + r.u(6000));
  let poly: Pt[] = [[0, 0], [W, 0], [W, D], [0, D]], shape = "rect";
  if (r.p(35)) { const cx = q(W * (0.4 + r.u(30) / 100)), cy = q(D * (0.4 + r.u(30) / 100)); poly = [[0, 0], [W, 0], [W, cy], [cx, cy], [cx, D], [0, D]]; shape = "L"; }
  const room: Room = { id: "r1", name: "Room", poly };
  const walls = wallsOf([room], r.pick([100, 150, 200]));
  const openings: Opening[] = [];
  for (const w of walls) {
    const L = len(w);
    let s = hard && r.p(20) ? 0 : q(r.u(600));
    while (s < L && openings.length < 8 && r.p(55)) {
      const door = r.p(45);
      const ow = door ? r.pick([700, 800, 900]) : q(500 + r.u(2000));
      if (s + ow > L) break;
      const sill = door ? 0 : hard && r.p(15) ? 0 : q(300 + r.u(900));
      const oh = door ? 2100 : hard && r.p(15) ? WALL_H - sill + 200 : q(600 + r.u(1200));
      openings.push({ id: `o${openings.length + 1}`, wall: w.id, kind: door ? "door" : "window", at: s, w: ow, h: oh, sill, swing: r.p(50) ? "left" : "right" });
      shape += door ? "D" : "W";
      s += ow + q(r.u(1500)) + (hard && r.p(20) ? 0 : 50);
    }
  }
  const furniture: Furn[] = [];
  for (let i = 0; i < r.u(5); i++) {
    const w = q(400 + r.u(1600)), d = q(300 + r.u(700));
    furniture.push({ id: `f${i + 1}`, room: "r1", kind: r.pick(["sofa", "table", "bookcase", "wardrobe"] as const), name: "x", x: q(r.u(W)), y: q(r.u(D)), rot: r.pick([0, 90, 180, 270] as const), w, d, h: 900, carcass: "white18", front: "oak18", handle: "", n: Math.max(1, Math.ceil(w / 1200)) });
  }
  return { h: { title: "t", rooms: [room], walls, openings, furniture }, shape };
}

/** Separate models. */
const cellsOf = (b: number[]) => { const out: string[] = []; for (let x = b[0]; x < b[2]; x += G) for (let y = b[1]; y < b[3]; y += G) out.push(`${x},${y}`); return out; };
function standModel(h: Home, p: Pt, r = 200): boolean {
  const poly = h.rooms[0].poly;
  const inP = (x: number, y: number) => { let c = false; for (let i = 0, j = poly.length - 1; i < poly.length; j = i++) { const [xi, yi] = poly[i], [xj, yj] = poly[j]; if ((yi > y) !== (yj > y) && x < ((xj - xi) * (y - yi)) / (yj - yi) + xi) c = !c; } return c; };
  // inside or on the edge: a hair inside along any direction
  if (![[0.5, 0.5], [-0.5, -0.5], [0.5, -0.5], [-0.5, 0.5]].some(([dx, dy]) => inP(p[0] + dx, p[1] + dy))) return false;
  for (const w of h.walls) {
    const x0 = Math.min(w.a[0], w.b[0]) - w.t / 2 - r, x1 = Math.max(w.a[0], w.b[0]) + w.t / 2 + r, y0 = Math.min(w.a[1], w.b[1]) - w.t / 2 - r, y1 = Math.max(w.a[1], w.b[1]) + w.t / 2 + r;
    if (!(p[0] > x0 && p[0] < x1 && p[1] > y0 && p[1] < y1)) continue;
    const horiz = w.a[1] === w.b[1];
    const sgn = Math.sign(horiz ? w.b[0] - w.a[0] : w.b[1] - w.a[1]);
    const s = sgn * ((horiz ? p[0] : p[1]) - (horiz ? w.a[0] : w.a[1]));
    const inDoor = h.openings.some((o) => o.wall === w.id && o.kind === "door" && s >= o.at + r && s <= o.at + o.w - r);
    if (!inDoor) return false;
  }
  return !(h.furniture ?? []).some((f) => { const [a, b, c, d] = footprint(f); return p[0] > a - r && p[0] < c + r && p[1] > b - r && p[1] < d + r; });
}

function check(seed: number, broken = 0): string {
  const { h } = makeHome(seed, seed % 2 === 0);
  for (const w of h.walls) {
    const os = h.openings.filter((o) => o.wall === w.id);
    const ps = wallPieces(w, os);
    const L = len(w);
    const area = ps.reduce((s, [a, b, c, d]) => s + (b - a) * (d - c), 0);
    const holes = os.reduce((s, o) => s + o.w * (Math.min(WALL_H, o.sill + o.h) - Math.min(WALL_H, o.sill)), 0);
    if (broken === 1 ? area - holes !== L * WALL_H : area !== L * WALL_H - holes) return `seed ${seed} ${w.id}: wall area ${area} ≠ ${L * WALL_H} − ${holes}`;
    for (let i = 0; i < ps.length; i++) for (let j = i + 1; j < ps.length; j++) { const [a, b, c, d] = ps[i], [e, f, g, k] = ps[j]; if (a < f && e < b && c < k && g < d) return `seed ${seed}: pieces overlap`; }
    if (ps.some(([a, b, c, d]) => a < 0 || b > L || c < 0 || d > WALL_H)) return `seed ${seed}: piece outside the wall`;
    for (const o of os.filter((o) => o.kind === "door")) {
      const shut = leaf(w, o, 0), wide = leaf(w, o, 90);
      const dist = (a: Pt, b: Pt) => Math.hypot(a[0] - b[0], a[1] - b[1]);
      if (Math.abs(dist(shut.hinge, shut.tip) - o.w) > 1e-6 || Math.abs(dist(wide.hinge, wide.tip) - o.w) > 1e-6) return `seed ${seed}: leaf length`;
      const ux = (w.b[0] - w.a[0]) / L, uy = (w.b[1] - w.a[1]) / L;
      const along = ((shut.tip[0] - shut.hinge[0]) * ux + (shut.tip[1] - shut.hinge[1]) * uy);
      const out = ((wide.tip[0] - wide.hinge[0]) * -uy + (wide.tip[1] - wide.hinge[1]) * ux) * (broken === 2 ? -1 : 1);
      if (Math.abs(along - o.w) > 1e-6 || Math.abs(out - side(o) * o.w) > 1e-6) return `seed ${seed}: door ${o.id} turns the wrong way`;
      // blocked: any furniture cell in the square on its side
      const hx = o.w + w.t / 2;
      const horiz = w.a[1] === w.b[1];
      const s0 = Math.min(shut.hinge[horiz ? 0 : 1], shut.tip[horiz ? 0 : 1]), s1 = Math.max(shut.hinge[horiz ? 0 : 1], shut.tip[horiz ? 0 : 1]);
      const c = horiz ? w.a[1] : w.a[0];
      const n = horiz ? ux : -uy; // the left normal's plan component across the wall: (-uy, ux)
      const lo = side(o) * (horiz ? ux : -uy) > 0 ? c : c - hx, hi = lo === c ? c + hx : c;
      void n;
      const sq = new Set(cellsOf(horiz ? [s0, lo, s1, hi] : [lo, s0, hi, s1]));
      const want = (h.furniture ?? []).find((f) => cellsOf(footprint(f)).some((x) => sq.has(x)))?.id ?? null;
      if (doorBlockedBy(h, o) !== want) return `seed ${seed}: ${o.id} blocked by ${doorBlockedBy(h, o)}, model ${want}`;
    }
  }
  for (const room of h.rooms) { const a = floorRects(room.poly).reduce((s, [x0, y0, x1, y1]) => s + (x1 - x0) * (y1 - y0), 0); if (a !== areaMm2(room.poly)) return `seed ${seed}: floor ${a} ≠ ${areaMm2(room.poly)}`; }
  const r = new R(seed + 99);
  const [W, D] = [Math.max(...h.rooms[0].poly.map((p) => p[0])), Math.max(...h.rooms[0].poly.map((p) => p[1]))];
  for (let i = 0; i < 40; i++) { const p: Pt = [q(r.u(W + 400)) - 200, q(r.u(D + 400)) - 200]; if (canStand(h, p) !== standModel(h, p)) return `seed ${seed}: stand at ${p}: ${canStand(h, p)}`; }
  // HR1: "Render this room" stands somewhere free inside the room and looks across it; an empty room always has a spot
  for (const room of h.rooms) {
    const c = roomCamera(h, room.id);
    const empty = roomCamera({ ...h, furniture: [] }, room.id);
    if (!empty) return `seed ${seed}: no spot in an empty room`;
    if (c) {
      const inRoom = floorRects(room.poly).some(([x0, y0, x1, y1]) => c.at[0] >= x0 && c.at[0] <= x1 && c.at[1] >= y0 && c.at[1] <= y1);
      if (!inRoom || !canStand(h, c.at) || !standModel(h, c.at)) return `seed ${seed}: render spot ${c.at} not free in the room`;
      if (c.look[0] === c.at[0] && c.look[1] === c.at[1]) return `seed ${seed}: looks at its own feet`;
    }
  }
  const bs = homeBoxes(h, Object.fromEntries(h.openings.map((o) => [o.id, 1])));
  if (!bs.every((b) => [b.x, b.y, b.z, b.sx, b.sy, b.sz, b.ry].every(Number.isFinite) && b.sx > 0 && b.sy > 0 && b.sz > 0)) return `seed ${seed}: a bad box`;
  return "";
}
const range = (a: number, n: number) => Array.from({ length: n }, (_, i) => a + i);
const run = (seeds: number[], broken = 0) => { let first = "", pass = 0; const sh = new Set<string>(); for (const s of seeds) { const e = check(s, broken); if (e) first ||= e; else { pass++; const { h, shape } = makeHome(s, s % 2 === 0); sh.add(shape + "|" + h.walls[0].t + "|" + (h.furniture ?? []).map((f) => f.kind + f.rot).join(",") + "|" + h.openings.filter((o) => o.kind === "door").map((o) => (doorBlockedBy(h, o) ? "B" : "o") + o.swing![0]).join("")); } } return { first, pass, share: (sh.size * 100) / seeds.length }; };
const FULL = (globalThis as unknown as { process?: { env: Record<string, string | undefined> } }).process?.env.HOME_FULL === "1";

describe("whole home in 3D", () => {
  it("the agreed example: walls with holes, the door opens, the walk starts in the living room", () => {
    const h = { ...exampleHome(), furniture: exampleFurniture() };
    const d1 = h.openings.find((o) => o.id === "d1")!;
    expect(doorBlockedBy(h, d1)).toBe(null);
    const bs = homeBoxes(h, { d1: 1 });
    expect(bs.filter((b) => b.part === "door")).toHaveLength(1);
    expect(bs.filter((b) => b.part === "glass")).toHaveLength(1);
    expect(bs.filter((b) => b.part === "floor")).toHaveLength(7);
    const start = walkStart(h)!;
    expect(start[0] >= 0 && start[0] <= 6000 && start[1] >= 0 && start[1] <= 5000).toBe(true); // Living (the biggest)
    // a wardrobe placed in the door's way on its side: the door stays shut and names it
    const blocked = { ...h, furniture: [...h.furniture, { ...exampleFurniture()[1], id: "f9", room: "r5", x: 1000, y: 5075 }] };
    expect(doorBlockedBy(blocked, d1) ?? doorBlockedBy({ ...blocked, openings: blocked.openings.map((o) => (o.id === "d1" ? { ...o, swing: "right" as const } : o)) }, { ...d1, swing: "right" })).toBe("f9");
  });
  it("2,500 random homes every run", () => {
    const s0 = 3_000_000 + (Math.floor(Date.now() / 1000) % 10_000) * 2_500;
    expect(run(range(s0, 2500)).first).toBe("");
  }, 120_000);
  it("broken models are caught", () => { for (const b of [1, 2]) expect(run(range(1, 500), b).pass).toBeLessThan(500); }, 120_000);
  it.runIf(FULL)("10,000 + held-out", () => {
    for (const [name, seeds] of [["home 3d", range(1, 10_000)], ["held-out", range(9_100_001, 10_000)]] as const) {
      const r = run(seeds);
      console.log(`${name}: ${r.pass}/10000, different ${r.share.toFixed(1)} %`);
      expect(r.first).toBe("");
      expect(r.share).toBeGreaterThanOrEqual(60);
    }
  }, 600_000);
});

describe("walk start", () => {
  it("faces the longest free view, never straight into a wall", () => {
    const h = { ...exampleHome(), furniture: exampleFurniture() };
    const p = walkStart(h)!;
    const yaw = walkFacing(h, p);
    // one step ahead must be free
    expect(canStand(h, [p[0] + Math.sin(yaw) * 500, p[1] - Math.cos(yaw) * 500])).toBe(true);
  });
});
