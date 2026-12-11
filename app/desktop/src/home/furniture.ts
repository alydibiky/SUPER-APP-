// Whole home, step 2 (Ali's OK 2026-12-11, HE3 in mockups/home_combined.html): furniture for every room.
// Board-made pieces (wardrobe, bed, desk, TV unit, bookcase) become exact parts and go into ONE cutting list for the
// home, with the same materials library, sheet nesting, edge tape and hardware as the kitchen studio. Bought things
// (sofa, fridge, table…) are placed at their real sizes and listed, never cut. Code checks every piece: whole mm,
// inside its room, not on another piece, not in a door's swing. Millimetres; x right, y down (like the plan).

import { addHardware, hardware, material, NO_HARDWARE, parts as unitParts, SHELF_BACK, split, type Hardware, type Part, type Unit } from "../studio/units";
import { len, type Home, type Pt, type Wall } from "./plan";

export type BoardKind = "wardrobe" | "bed" | "desk" | "tv" | "bookcase";
export type BoughtKind = "sofa" | "armchair" | "fridge" | "washer" | "table" | "chair" | "mattress";
export type FurnKind = BoardKind | BoughtKind;
export const BOARD: BoardKind[] = ["wardrobe", "bed", "desk", "tv", "bookcase"];
export const BOUGHT: BoughtKind[] = ["sofa", "armchair", "fridge", "washer", "table", "chair", "mattress"];
export const isBoard = (k: FurnKind): k is BoardKind => (BOARD as string[]).includes(k);

/** One piece in a room. (x, y) = its top-left corner on the plan; `rot` 90/270 swaps width and depth on the plan. */
export interface Furn {
  id: string; room: string; kind: FurnKind; name: string;
  x: number; y: number; rot: 0 | 90 | 180 | 270;
  w: number; d: number; h: number;
  carcass: string; front: string; handle: string;
  /** wardrobe / TV unit: how many sections; bookcase: shelves */
  n: number;
}

/** Sizes each kind may have (mm), and its usual size when placed. */
export const LIMITS: Record<FurnKind, { w: [number, number]; d: [number, number]; h: [number, number]; std: [number, number, number]; n?: [number, number, number] }> = {
  wardrobe: { w: [400, 4800], d: [450, 700], h: [1200, 2400], std: [2000, 600, 2400], n: [1, 6, 2] },
  bed: { w: [936, 2036], d: [1936, 2236], h: [300, 1200], std: [1636, 2036, 1000] },
  desk: { w: [600, 2400], d: [400, 900], h: [650, 800], std: [1200, 600, 750] },
  tv: { w: [600, 3600], d: [300, 600], h: [300, 700], std: [1800, 400, 450], n: [1, 4, 2] },
  bookcase: { w: [300, 1200], d: [200, 450], h: [600, 2400], std: [800, 300, 1800], n: [0, 8, 4] },
  sofa: { w: [1200, 3600], d: [700, 1100], h: [600, 1100], std: [2200, 900, 850] },
  armchair: { w: [600, 1200], d: [600, 1100], h: [600, 1200], std: [800, 850, 900] },
  fridge: { w: [500, 1000], d: [550, 800], h: [800, 2000], std: [700, 700, 1850] },
  washer: { w: [550, 700], d: [400, 700], h: [800, 950], std: [600, 600, 850] },
  table: { w: [600, 3000], d: [600, 1400], h: [700, 800], std: [1600, 900, 750] },
  chair: { w: [350, 650], d: [400, 650], h: [750, 1100], std: [450, 500, 900] },
  mattress: { w: [900, 2000], d: [1900, 2200], h: [150, 350], std: [1600, 2000, 250] },
};

/** The plan footprint: [x0, y0, x1, y1]. */
export function footprint(f: Furn): [number, number, number, number] {
  const turned = f.rot === 90 || f.rot === 270;
  const [W, D] = turned ? [f.d, f.w] : [f.w, f.d];
  return [f.x, f.y, f.x + W, f.y + D];
}

// ---- board parts ------------------------------------------------------------------------------------------------

/** Wardrobe and TV unit are rows of units (the kitchen's exact parts); their widths fill the piece exactly. */
export function unitsOf(f: Furn): Unit[] {
  if (f.kind !== "wardrobe" && f.kind !== "tv") return [];
  return split(f.w, f.n, 0).map((w, i) => ({
    id: `${f.id}.${i + 1}`, kind: f.kind === "wardrobe" ? "tall" : (i % 2 ? "drawers" : "base"), w, h: f.h, d: f.d,
    shelves: f.kind === "wardrobe" ? 4 : f.kind === "tv" && i % 2 ? 0 : 1, drawers: f.kind === "tv" && i % 2 ? 2 : 0,
    carcass: f.carcass, front: f.front, handle: f.handle,
  }));
}

/** Every board of one piece (nothing for a bought thing). */
export function furnParts(f: Furn): Part[] {
  if (!isBoard(f.kind)) return [];
  if (f.kind === "wardrobe" || f.kind === "tv") return unitsOf(f).flatMap((u) => unitParts(u));
  const t = material(f.carcass).t;
  const out: Part[] = [];
  const add = (name: string, mat: string, l: number, w: number, band: Part["band"], n = 1) => { for (let i = 0; i < n; i++) out.push({ unit: f.id, name, material: mat, l, w, band }); };
  const front: Part["band"] = [true, false, false, false], all4: Part["band"] = [true, true, true, true];
  if (f.kind === "desk") {
    add("Top", f.carcass, f.w, f.d, all4);
    add("Leg panel", f.carcass, f.h - t, f.d - 20, [true, false, true, false], 2);
    add("Modesty panel", f.carcass, f.w - 2 * t, 300, [true, false, false, false]);
  } else if (f.kind === "bookcase") {
    add("Side", f.carcass, f.h, f.d, front, 2);
    add("Top", f.carcass, f.w - 2 * t, f.d, front);
    add("Bottom", f.carcass, f.w - 2 * t, f.d, front);
    add("Shelf", f.carcass, f.w - 2 * t, f.d - SHELF_BACK / 3, front, f.n);
    add("Back", "hdf3", f.w - 2, f.h - 2, [false, false, false, false]);
  } else if (f.kind === "bed") {
    // a frame around the mattress (w − 2t wide inside), the headboard in the front material, a platform in pieces
    const mw = f.w - 2 * t, ml = f.d - 2 * t;
    add("Headboard", f.front, f.w, Math.max(f.h, 400), all4);
    add("Footboard", f.carcass, f.w, 350, all4);
    add("Side rail", f.carcass, ml, 300, [true, false, false, false], 2);
    for (const pl of split(ml, Math.ceil(ml / 1000), 0)) add("Platform", f.carcass, mw, pl, [false, false, false, false]);
  }
  return out;
}

/** The hardware to buy for one piece. */
export function furnHardware(f: Furn): Hardware {
  if (f.kind === "wardrobe" || f.kind === "tv") return unitsOf(f).map((u) => { const h = hardware(u); return { ...h, legs: f.kind === "wardrobe" ? 0 : h.legs }; }).reduce(addHardware, NO_HARDWARE);
  if (f.kind === "bookcase") return { ...NO_HARDWARE, shelfPins: 4 * f.n };
  if (f.kind === "bed") return { ...NO_HARDWARE, legs: 6 };
  return NO_HARDWARE;
}

// ---- checks -----------------------------------------------------------------------------------------------------

/** Problems with one piece's own numbers. */
export function furnProblems(f: Furn): string[] {
  const p: string[] = [];
  const L = LIMITS[f.kind];
  if (!L) return [`${f.id}: unknown_kind`];
  if (![f.x, f.y, f.w, f.d, f.h].every(Number.isInteger)) p.push(`${f.id}: whole_mm`);
  if (![0, 90, 180, 270].includes(f.rot)) p.push(`${f.id}: turn_0_90_180_270`);
  for (const [k, v, r] of [["width", f.w, L.w], ["depth", f.d, L.d], ["height", f.h, L.h]] as const)
    if (v < r[0] || v > r[1]) p.push(`${f.id}: ${k}_${r[0]}_${r[1]}`);
  if (L.n && (!Number.isInteger(f.n) || f.n < L.n[0] || f.n > L.n[1])) p.push(`${f.id}: ${f.kind === "bookcase" ? "shelves" : "sections"}_${L.n[0]}_${L.n[1]}`);
  if (f.kind === "wardrobe" || f.kind === "tv") {
    const us = unitsOf(f);
    if (us.some((u) => u.w > 1200)) p.push(`${f.id}: sections_too_wide_add_a_section`);
    if (us.some((u) => u.w - 2 * material(f.carcass).t < 100)) p.push(`${f.id}: sections_too_narrow`);
  }
  return p;
}

/** The square in front of a door (both sides of its wall, door width deep), where nothing may stand. */
export function swingBoxes(w: Wall, at: number, dw: number): [number, number, number, number][] {
  const L = len(w);
  const ux = (w.b[0] - w.a[0]) / L, uy = (w.b[1] - w.a[1]) / L;
  const p0: Pt = [w.a[0] + ux * at, w.a[1] + uy * at], p1: Pt = [w.a[0] + ux * (at + dw), w.a[1] + uy * (at + dw)];
  const nx = -uy, ny = ux, half = w.t / 2;
  const box = (s: number): [number, number, number, number] => {
    const q = [p0, p1, [p0[0] + nx * s * (half + dw), p0[1] + ny * s * (half + dw)], [p1[0] + nx * s * (half + dw), p1[1] + ny * s * (half + dw)]] as Pt[];
    return [Math.min(...q.map((v) => v[0])), Math.min(...q.map((v) => v[1])), Math.max(...q.map((v) => v[0])), Math.max(...q.map((v) => v[1]))];
  };
  return [box(1), box(-1)];
}
const overlaps = (a: number[], b: number[]) => a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3];

/** Is a rectangle inside a room (on the edge is fine)? Exact for rooms with straight 0/90° sides. */
export function rectInRoom(r: [number, number, number, number], poly: Pt[]): boolean {
  const xs = [...new Set([r[0], r[2], ...poly.map((q) => q[0]).filter((x) => x > r[0] && x < r[2])])].sort((a, b) => a - b);
  const ys = [...new Set([r[1], r[3], ...poly.map((q) => q[1]).filter((y) => y > r[1] && y < r[3])])].sort((a, b) => a - b);
  const inOrOn = (q: Pt) => {
    let c = false;
    for (let i = 0, j = poly.length - 1; i < poly.length; j = i++) {
      const [xi, yi] = poly[i], [xj, yj] = poly[j];
      if ((xj - xi) * (q[1] - yi) - (yj - yi) * (q[0] - xi) === 0 && Math.min(xi, xj) <= q[0] && q[0] <= Math.max(xi, xj) && Math.min(yi, yj) <= q[1] && q[1] <= Math.max(yi, yj)) return true;
      if ((yi > q[1]) !== (yj > q[1]) && q[0] < ((xj - xi) * (q[1] - yi)) / (yj - yi) + xi) c = !c;
    }
    return c;
  };
  // every cell's middle (the rectangle cut by the room's corner lines) must be in the room
  for (let i = 1; i < xs.length; i++) for (let j = 1; j < ys.length; j++) if (!inOrOn([(xs[i - 1] + xs[i]) / 2, (ys[j - 1] + ys[j]) / 2])) return false;
  return [[r[0], r[1]], [r[2], r[1]], [r[2], r[3]], [r[0], r[3]]].every((q) => inOrOn(q as Pt));
}

/** Every problem with the furniture of a home; empty = right. Each names the piece and what to change. */
export function homeFurnProblems(h: Home, fs: Furn[]): string[] {
  const p: string[] = [];
  if (new Set(fs.map((f) => f.id)).size !== fs.length) p.push("ids_not_unique");
  for (const f of fs) {
    p.push(...furnProblems(f));
    const r = h.rooms.find((x) => x.id === f.room);
    const fp = footprint(f);
    if (!r) p.push(`${f.id}: no_such_room`);
    else if (!rectInRoom(fp, r.poly)) p.push(`${f.id}: outside_${r.name}`);
    // the wall's own thickness (straight walls): furniture stands in front of it, not in it
    for (const w of h.walls) {
      if (w.a[0] !== w.b[0] && w.a[1] !== w.b[1]) continue;
      const half = w.t / 2;
      const wb = [Math.min(w.a[0], w.b[0]) - half, Math.min(w.a[1], w.b[1]) - half, Math.max(w.a[0], w.b[0]) + half, Math.max(w.a[1], w.b[1]) + half];
      if (overlaps(fp, wb)) { p.push(`${f.id}: into_wall_${w.id}`); break; }
    }
    for (const o of h.openings.filter((o) => o.kind === "door")) {
      const w = h.walls.find((x) => x.id === o.wall);
      if (w && swingBoxes(w, o.at, o.w).some((b) => overlaps(fp, b))) p.push(`${f.id}: in_the_swing_of_${o.id}`);
    }
  }
  for (let i = 0; i < fs.length; i++) for (let j = i + 1; j < fs.length; j++)
    if (overlaps(footprint(fs[i]), footprint(fs[j]))) p.push(`${fs[i].id} and ${fs[j].id} overlap`);
  return [...new Set(p)];
}

// ---- the home's cutting list --------------------------------------------------------------------------------------

export interface HomeCut { parts: Part[]; hardware: Hardware; bought: { id: string; name: string; kind: BoughtKind; size: string }[] }
/** ONE list for the whole home: every board part of every board-made piece, the hardware, the bought things. */
export function homeCut(fs: Furn[]): HomeCut {
  const board = fs.filter((f) => isBoard(f.kind));
  return {
    parts: board.flatMap(furnParts),
    hardware: board.map(furnHardware).reduce(addHardware, NO_HARDWARE),
    bought: fs.filter((f) => !isBoard(f.kind)).map((f) => ({ id: f.id, name: f.name, kind: f.kind as BoughtKind, size: `${f.w} × ${f.d} × ${f.h}` })),
  };
}

let n = 0;
/** A new piece at its usual size, its top-left at (x, y). */
export function newFurn(kind: FurnKind, room: string, x: number, y: number, ids: string[] = []): Furn {
  const L = LIMITS[kind];
  let id = `f${++n}`;
  while (ids.includes(id)) id = `f${++n}`;
  return { id, room, kind, name: kind[0].toUpperCase() + kind.slice(1), x, y, rot: 0, w: L.std[0], d: L.std[1], h: L.std[2], carcass: "white18", front: "oak18", handle: kind === "wardrobe" || kind === "tv" ? "bar160" : "", n: L.n?.[2] ?? 0 };
}

/** The agreed example's furniture (home_combined.html): Bedroom 2 with a bed, a wardrobe and a desk; a sofa and a TV unit in the living room. */
export function exampleFurniture(): Furn[] {
  const F = (id: string, kind: FurnKind, room: string, x: number, y: number, over: Partial<Furn> = {}): Furn => ({ ...newFurn(kind, room, x, y), id, ...over });
  return [
    F("f1", "bed", "r6", 5500, 7800, { w: 1636, d: 2036 }),
    F("f2", "wardrobe", "r6", 4500 + 75, 5000 + 75, { w: 2000, n: 2 }),
    F("f3", "desk", "r6", 8500 - 75 - 600, 7600, { rot: 90 }),
    F("f4", "sofa", "r1", 3600, 3800),
    F("f5", "tv", "r1", 1700, 75, { w: 1800 }),
  ];
}
