// Design studio (Ali's OK path: KV2, KS1+KS2, KC2+KC3, KR2; page mockups/studio_learn_auto_combined.html, DS-U1–U7).
// The exact part: every board of every unit, the fronts, the edge tape and the hardware, from the unit's numbers.
// Code, never the AI: real wood is cut from this. All sizes are whole millimetres.

export type UnitKind = "base" | "sink" | "drawers" | "wall" | "tall";
export interface Unit {
  id: string;
  kind: UnitKind;
  w: number; h: number; d: number;   // outside sizes, mm
  shelves: number;                   // inside shelves
  drawers: number;                   // drawer fronts (kind "drawers")
  carcass: string; front: string;    // material ids
  handle: string;                    // handle id ("" = none / push to open)
}
export interface Material { id: string; name: string; use: "board" | "front" | "back" | "top"; t: number; color: string; grain: boolean; rough: number }

/** The materials library (DS-U5). Colours are what the 3D and the render use; `grain` = wood pattern: never turned. */
export const MATERIALS: Material[] = [
  { id: "white18", name: "White matt melamine 18 mm", use: "board", t: 18, color: "#f3efe6", grain: false, rough: 0.6 },
  { id: "grey18", name: "Light grey melamine 18 mm", use: "board", t: 18, color: "#cfd2d4", grain: false, rough: 0.6 },
  { id: "oak18", name: "Oak veneer 18 mm", use: "front", t: 18, color: "#c9a77c", grain: true, rough: 0.45 },
  { id: "walnut18", name: "Walnut veneer 18 mm", use: "front", t: 18, color: "#5b3a24", grain: true, rough: 0.45 },
  { id: "whiteglossmdf", name: "White gloss MDF 18 mm", use: "front", t: 18, color: "#f7f7f5", grain: false, rough: 0.08 },
  { id: "blackmdf", name: "Black matt MDF 18 mm", use: "front", t: 18, color: "#2b2b2b", grain: false, rough: 0.7 },
  { id: "sagemdf", name: "Sage green MDF 18 mm", use: "front", t: 18, color: "#7a8f80", grain: false, rough: 0.6 },
  { id: "hdf3", name: "White HDF back 3 mm", use: "back", t: 3, color: "#efece4", grain: false, rough: 0.7 },
  { id: "marble", name: "White marble worktop 20 mm", use: "top", t: 20, color: "#e9e6e1", grain: false, rough: 0.15 },
];
export const material = (id: string): Material => MATERIALS.find((m) => m.id === id) ?? MATERIALS[0];

export const GAP = 3;        // between fronts and around them, mm
export const RAIL = 100;     // top rails of base units, mm
export const SHELF_BACK = 60; // shelves stop 60 mm before the back (564 × 500 in a 560-deep unit, as on the agreed page)

/** One rectangle to cut. `band` = the edges that get edge tape: [length side 1, length side 2, width side 1, width side 2]. */
export interface Part { unit: string; name: string; material: string; l: number; w: number; band: [boolean, boolean, boolean, boolean] }
export interface Hardware { hinges: number; runners: number; legs: number; handles: number; shelfPins: number }

/** `n` pieces that fill `total` exactly with `gap` between them (n − 1 gaps); the first pieces take any extra mm.
 *  The fronts of a unit fill its width (or height) minus one GAP, so neighbouring units' fronts are GAP apart. */
export function split(total: number, n: number, gap: number): number[] {
  if (n <= 0) return [];
  const free = total - gap * (n - 1);
  const base = Math.floor(free / n);
  const extra = free - base * n;
  return Array.from({ length: n }, (_, i) => base + (i < extra ? 1 : 0));
}
/** How many doors a unit gets: one up to 600 mm wide, else two (drawer units have fronts instead). */
export const doorsOf = (u: Unit) => (u.kind === "drawers" ? 0 : u.w <= 600 ? 1 : 2);
/** Hinges per door by its height (2 up to 900 mm, 3 up to 1,600 mm, else 4). */
export const hingesPerDoor = (h: number) => (h <= 900 ? 2 : h <= 1600 ? 3 : 4);

/** Problems with a unit's numbers, before anything is cut. */
export function unitProblems(u: Unit): string[] {
  const p: string[] = [];
  const whole = (x: number) => Number.isInteger(x) && x > 0;
  if (![u.w, u.h, u.d].every(whole)) p.push("sizes_whole_mm");
  const t = material(u.carcass).t;
  if (u.w < 150 || u.w > 1200) p.push("width_150_1200");
  if (u.h < 300 || u.h > 2400) p.push("height_300_2400");
  if (u.d < 250 || u.d > 700) p.push("depth_250_700");
  if (u.w - 2 * t < 100) p.push("too_narrow_inside");
  if (!Number.isInteger(u.shelves) || u.shelves < 0 || u.shelves > 8) p.push("shelves_0_8");
  if (u.kind === "drawers" && (!Number.isInteger(u.drawers) || u.drawers < 1 || u.drawers > 6)) p.push("drawers_1_6");
  if (u.kind === "drawers" && u.shelves > 0) p.push("no_shelves_in_drawers");
  return p;
}

/** Every part of one unit. */
export function parts(u: Unit, back = "hdf3"): Part[] {
  const t = material(u.carcass).t;
  const inner = u.w - 2 * t;
  const out: Part[] = [];
  const add = (name: string, mat: string, l: number, w: number, band: Part["band"], n = 1) => { for (let i = 0; i < n; i++) out.push({ unit: u.id, name, material: mat, l, w, band }); };
  add("Side", u.carcass, u.h, u.d, [true, false, false, false], 2);            // front edge taped
  add("Bottom", u.carcass, inner, u.d, [true, false, false, false]);
  if (u.kind === "base" || u.kind === "sink" || u.kind === "drawers") add("Rail", u.carcass, inner, RAIL, [false, false, false, false], 2);
  else add("Top", u.carcass, inner, u.d, [true, false, false, false]);
  add("Shelf", u.carcass, inner, u.d - SHELF_BACK, [true, false, false, false], u.kind === "sink" ? 0 : u.shelves);
  add("Back", back, u.w - 2, u.h - 2, [false, false, false, false]);
  const all4: Part["band"] = [true, true, true, true];
  if (u.kind === "drawers") {
    for (const fh of split(u.h - GAP, u.drawers, GAP)) add("Drawer front", u.front, u.w - GAP, fh, all4);
  } else {
    for (const dw of split(u.w - GAP, doorsOf(u), GAP)) add("Door", u.front, u.h - GAP, dw, all4);
  }
  return out;
}

/** The hardware to buy for one unit (KC3). */
export function hardware(u: Unit): Hardware {
  const doors = doorsOf(u);
  const dh = u.h - GAP;
  const floorUnit = u.kind !== "wall";
  const shelves = u.kind === "sink" ? 0 : u.shelves;
  return {
    hinges: doors * hingesPerDoor(dh),
    runners: u.kind === "drawers" ? u.drawers : 0,
    legs: floorUnit ? 4 : 0,
    handles: u.handle ? (u.kind === "drawers" ? u.drawers : doors) : 0,
    shelfPins: shelves * 4,
  };
}

export const addHardware = (a: Hardware, b: Hardware): Hardware => ({
  hinges: a.hinges + b.hinges, runners: a.runners + b.runners, legs: a.legs + b.legs, handles: a.handles + b.handles, shelfPins: a.shelfPins + b.shelfPins });
export const NO_HARDWARE: Hardware = { hinges: 0, runners: 0, legs: 0, handles: 0, shelfPins: 0 };

/** Edge tape per material, in whole millimetres (the taped edges' lengths). */
export function edgeTape(ps: Part[]): Record<string, number> {
  const m: Record<string, number> = {};
  for (const p of ps) {
    const mm = (p.band[0] ? p.l : 0) + (p.band[1] ? p.l : 0) + (p.band[2] ? p.w : 0) + (p.band[3] ? p.w : 0);
    if (mm) m[p.material] = (m[p.material] ?? 0) + mm;
  }
  return m;
}

/** Board area per material in square millimetres (exact integers). */
export function areaByMaterial(ps: Part[]): Record<string, number> {
  const m: Record<string, number> = {};
  for (const p of ps) m[p.material] = (m[p.material] ?? 0) + p.l * p.w;
  return m;
}

let n = 0;
export const newUnit = (kind: UnitKind, w: number, over: Partial<Unit> = {}): Unit => {
  const tall = kind === "tall", wall = kind === "wall";
  return { id: `u${++n}`, kind, w, h: tall ? 2100 : wall ? 720 : 720, d: wall ? 320 : 560, shelves: kind === "drawers" || kind === "sink" ? 0 : tall ? 4 : 1,
    drawers: kind === "drawers" ? 3 : 0, carcass: "white18", front: "oak18", handle: "bar160", ...over };
};
