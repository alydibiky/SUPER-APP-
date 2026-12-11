// Whole home, step 1 (Ali's OK 2026-12-11, mockups/home_combined.html): the exact part of the plan, by code.
// Walls (centre lines + thickness), doors and windows placed along a wall, rooms as polygons with their areas.
// Every number Ali sees (lengths, areas, the total, what is wrong) comes from here; the screen only draws and edits.
// Millimetres, whole numbers; x to the right, y down (like the screen).

export type Pt = [number, number];
export interface Wall { id: string; a: Pt; b: Pt; t: number }
export interface Opening { id: string; wall: string; kind: "door" | "window"; at: number; w: number; h: number; sill: number; swing?: "left" | "right" }
export interface Room { id: string; name: string; poly: Pt[]; floor?: string; walls?: string; ceiling?: number }
export interface Home { title: string; walls: Wall[]; openings: Opening[]; rooms: Room[]; furniture?: import("./furniture").Furn[] }

export const SNAP = 10;          // points snap to 10 mm
export const DOOR = { min: 600, max: 1200 };
export const WINDOW = { min: 300, max: 4000 };

export const len = (w: Wall) => Math.round(Math.hypot(w.b[0] - w.a[0], w.b[1] - w.a[1]));
/** Twice the signed area (shoelace) — whole numbers stay exact; area in mm² is half of it. */
export function area2(p: Pt[]): number {
  let s = 0;
  for (let i = 0; i < p.length; i++) { const [x1, y1] = p[i], [x2, y2] = p[(i + 1) % p.length]; s += x1 * y2 - x2 * y1; }
  return s;
}
export const areaMm2 = (p: Pt[]) => Math.abs(area2(p)) / 2;
/** m² with 2 decimals, the way Ali reads it. */
export const m2 = (mm2: number) => (Math.round(mm2 / 1e4) / 100).toFixed(2);
export const totalArea = (h: Home) => h.rooms.reduce((s, r) => s + areaMm2(r.poly), 0);

/** Drawing (HV1): the next corner snaps to 10 mm, to a nearby corner (within `near`), and to 0/90° from the last one. */
export function snap(p: Pt, from: Pt | null, corners: Pt[], near = 150): Pt {
  const hit = corners.find((c) => Math.hypot(c[0] - p[0], c[1] - p[1]) <= near);
  if (hit) return [hit[0], hit[1]];
  let [x, y] = p.map((v) => Math.round(v / SNAP) * SNAP) as Pt;
  if (from) { if (Math.abs(x - from[0]) < Math.abs(y - from[1])) x = from[0]; else y = from[1]; } // straight
  return [x, y];
}
/** "4500 Enter": the next corner at exactly that length, in the direction the mouse points (straight). */
export function typed(from: Pt, toward: Pt, mm: number): Pt {
  const dx = toward[0] - from[0], dy = toward[1] - from[1];
  if (Math.abs(dx) >= Math.abs(dy)) return [from[0] + Math.sign(dx || 1) * mm, from[1]];
  return [from[0], from[1] + Math.sign(dy || 1) * mm];
}

// ---- checks ---------------------------------------------------------------------------------------------------
const cross = (o: Pt, a: Pt, b: Pt) => (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0]);
/** Do two segments cross in their insides (touching at an end or along a shared edge is not crossing)? */
function properCross(a: Pt, b: Pt, c: Pt, d: Pt): boolean {
  const d1 = cross(c, d, a), d2 = cross(c, d, b), d3 = cross(a, b, c), d4 = cross(a, b, d);
  return ((d1 > 0 && d2 < 0) || (d1 < 0 && d2 > 0)) && ((d3 > 0 && d4 < 0) || (d3 < 0 && d4 > 0));
}
export function selfCrossing(p: Pt[]): boolean {
  const n = p.length;
  for (let i = 0; i < n; i++) for (let j = i + 1; j < n; j++) {
    if (Math.abs(i - j) <= 1 || (i === 0 && j === n - 1)) continue;
    if (properCross(p[i], p[(i + 1) % n], p[j], p[(j + 1) % n])) return true;
  }
  return false;
}
/** Is a point strictly inside a polygon (ray casting; points on an edge count as outside)? */
export function inside(q: Pt, p: Pt[]): boolean {
  let c = false;
  for (let i = 0, j = p.length - 1; i < p.length; j = i++) {
    const [xi, yi] = p[i], [xj, yj] = p[j];
    if (cross(p[j], p[i], q) === 0 && Math.min(xi, xj) <= q[0] && q[0] <= Math.max(xi, xj) && Math.min(yi, yj) <= q[1] && q[1] <= Math.max(yi, yj)) return false;
    if ((yi > q[1]) !== (yj > q[1]) && q[0] < ((xj - xi) * (q[1] - yi)) / (yj - yi) + xi) c = !c;
  }
  return c;
}
/** Two rooms overlap when they share any floor. Cut both by every corner's x and y line; a piece whose middle lies
 *  inside both is shared floor (exact for straight 0/90° walls, which drawing snaps to), and any crossing of edges
 *  counts too (for a slanted wall). Touching along a side is not overlapping. */
export function roomsOverlap(a: Pt[], b: Pt[]): boolean {
  for (let i = 0; i < a.length; i++) for (let j = 0; j < b.length; j++)
    if (properCross(a[i], a[(i + 1) % a.length], b[j], b[(j + 1) % b.length])) return true;
  const xs = [...new Set([...a, ...b].map((q) => q[0]))].sort((x, y) => x - y);
  const ys = [...new Set([...a, ...b].map((q) => q[1]))].sort((x, y) => x - y);
  for (let i = 1; i < xs.length; i++) for (let j = 1; j < ys.length; j++) {
    const c: Pt = [(xs[i - 1] + xs[i]) / 2, (ys[j - 1] + ys[j]) / 2];
    if (inside(c, a) && inside(c, b)) return true;
  }
  return false;
}

/** Every problem with a home; empty = it is right. Each says what to change. */
export function homeProblems(h: Home): string[] {
  const p: string[] = [];
  const ids = [...h.walls.map((w) => w.id), ...h.openings.map((o) => o.id), ...h.rooms.map((r) => r.id)];
  if (new Set(ids).size !== ids.length) p.push("ids_not_unique");
  const whole = (v: number) => Number.isInteger(v);
  for (const w of h.walls) {
    if (![...w.a, ...w.b, w.t].every(whole)) p.push(`${w.id}: whole_mm`);
    if (len(w) < 100) p.push(`${w.id}: wall_too_short`);
    if (w.t < 50 || w.t > 600) p.push(`${w.id}: thickness_50_600`);
  }
  const byWall = new Map<string, Opening[]>();
  for (const o of h.openings) {
    const w = h.walls.find((x) => x.id === o.wall);
    if (!w) { p.push(`${o.id}: no_such_wall`); continue; }
    if (![o.at, o.w, o.h, o.sill].every(whole)) p.push(`${o.id}: whole_mm`);
    const lim = o.kind === "door" ? DOOR : WINDOW;
    if (o.w < lim.min || o.w > lim.max) p.push(`${o.id}: ${o.kind}_width_${lim.min}_${lim.max}`);
    if (o.kind === "door" && o.sill !== 0) p.push(`${o.id}: door_starts_at_the_floor`);
    if (o.at < 0 || o.at + o.w > len(w)) p.push(`${o.id}: past_the_wall_end`);
    if (o.h < 300 || o.sill + o.h > 3000) p.push(`${o.id}: height`);
    byWall.set(o.wall, [...(byWall.get(o.wall) ?? []), o]);
  }
  for (const os of byWall.values()) {
    const s = [...os].sort((x, y) => x.at - y.at);
    for (let i = 1; i < s.length; i++) if (s[i - 1].at + s[i - 1].w > s[i].at) p.push(`${s[i - 1].id} and ${s[i].id} overlap`);
  }
  for (const r of h.rooms) {
    if (r.poly.length < 3 || !r.poly.flat().every(whole)) { p.push(`${r.id}: shape`); continue; }
    if (areaMm2(r.poly) < 1e6) p.push(`${r.id}: smaller_than_1_m2`);
    if (selfCrossing(r.poly)) p.push(`${r.id}: edges_cross`);
    if (!r.name.trim()) p.push(`${r.id}: needs_a_name`);
  }
  for (let i = 0; i < h.rooms.length; i++) for (let j = i + 1; j < h.rooms.length; j++)
    if (h.rooms[i].poly.length >= 3 && h.rooms[j].poly.length >= 3 && roomsOverlap(h.rooms[i].poly, h.rooms[j].poly)) p.push(`${h.rooms[i].id} and ${h.rooms[j].id} overlap`);
  return [...new Set(p)];
}

/** Walls along the edges of the rooms (each shared edge once), for a plan made from rooms (say it, HV3). */
export function wallsOf(rooms: Room[], t = 150): Wall[] {
  const seen = new Set<string>(), out: Wall[] = [];
  for (const r of rooms) for (let i = 0; i < r.poly.length; i++) {
    const a = r.poly[i], b = r.poly[(i + 1) % r.poly.length];
    const k = [a.join(","), b.join(",")].sort().join("|");
    if (seen.has(k)) continue;
    seen.add(k); out.push({ id: `w${out.length + 1}`, a, b, t });
  }
  return out;
}

/** The agreed example: the 120 m² flat, 12 × 10 m, 7 rooms (mockups/home_combined.html). */
export function exampleHome(): Home {
  const R = (id: string, name: string, x0: number, y0: number, x1: number, y1: number): Room => ({ id, name, poly: [[x0, y0], [x1, y0], [x1, y1], [x0, y1]] });
  const rooms = [R("r1", "Living", 0, 0, 6000, 5000), R("r2", "Kitchen", 6000, 0, 10000, 3500), R("r3", "Bath", 10000, 0, 12000, 3500),
    R("r4", "Hall", 6000, 3500, 12000, 5000), R("r5", "Bedroom 1", 0, 5000, 4500, 10000), R("r6", "Bedroom 2", 4500, 5000, 8500, 10000), R("r7", "Bedroom 3", 8500, 5000, 12000, 10000)];
  const walls = wallsOf(rooms);
  const same = (w: Wall, a: Pt, b: Pt) => (w.a.join() === a.join() && w.b.join() === b.join()) || (w.a.join() === b.join() && w.b.join() === a.join());
  const on = (a: Pt, b: Pt) => walls.find((w) => same(w, a, b))!.id;
  return {
    title: "Flat 120 m²", rooms, walls,
    openings: [
      { id: "d1", wall: on([4500, 5000], [0, 5000]), kind: "door", at: 2600, w: 800, h: 2100, sill: 0, swing: "left" },
      { id: "win1", wall: on([0, 0], [6000, 0]), kind: "window", at: 1000, w: 3500, h: 1400, sill: 900 },
    ],
  };
}
