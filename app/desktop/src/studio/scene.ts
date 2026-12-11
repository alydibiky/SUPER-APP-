// Design studio: where each box of the design stands in the room (millimetres, x along wall A, z along wall B,
// y up from the floor). Plain numbers only, so a test can check them; View3D.tsx draws these boxes with three.js.
import { doorsOf, GAP, material, split, type Unit } from "./units";
import type { Design } from "./layout";

export const PLINTH = 100;     // floor units stand on 100 mm legs
export const UPPER_AT = 1450;  // wall units' bottom edge from the floor
export const TOP_T = 20, TOP_OVER = 40; // worktop thickness and how far it sticks out over the fronts

export interface Box { unit: string; part: "carcass" | "front" | "top" | "handle"; x: number; y: number; z: number; sx: number; sy: number; sz: number; color: string; rough: number; mat: string }

function unitBoxes(u: Unit, wall: "A" | "B" | "island", at: number, room: Design["room"]): Box[] {
  const out: Box[] = [];
  const floor = u.kind !== "wall";
  const y0 = u.kind === "wall" ? UPPER_AT : PLINTH;
  const c = material(u.carcass), f = material(u.front);
  // the unit in its own frame: along the wall s ∈ [at, at+w], out from the wall t ∈ [0, d]
  const put = (part: Box["part"], s0: number, s1: number, t0: number, t1: number, y: number, h: number, color: string, rough: number, mat = "") => {
    if (wall === "A") out.push({ unit: u.id, part, x: (s0 + s1) / 2, z: (t0 + t1) / 2, y: y + h / 2, sx: s1 - s0, sz: t1 - t0, sy: h, color, rough, mat });
    else if (wall === "B") out.push({ unit: u.id, part, x: (t0 + t1) / 2, z: (s0 + s1) / 2, y: y + h / 2, sx: t1 - t0, sz: s1 - s0, sy: h, color, rough, mat });
    else { // the island stands in the middle of the room, its fronts facing wall A
      const cx = room.a / 2, cz = Math.max(room.b, 2400) / 2 + 300;
      out.push({ unit: u.id, part, x: cx + (s0 + s1) / 2 - at - u.w / 2, z: cz + (t0 + t1) / 2 - u.d / 2, y: y + h / 2, sx: s1 - s0, sz: t1 - t0, sy: h, color, rough, mat });
    }
  };
  put("carcass", at, at + u.w, 0, u.d - 18, y0, u.h, c.color, c.rough, c.id);
  const frontT0 = u.d - 18, frontT1 = u.d;
  if (u.kind === "drawers") {
    let y = y0 + GAP;
    for (const fh of split(u.h - GAP, u.drawers, GAP).slice().reverse()) {
      put("front", at + GAP / 2, at + u.w - GAP / 2, frontT0, frontT1, y, fh, f.color, f.rough, f.id);
      if (u.handle) put("handle", at + u.w / 2 - 80, at + u.w / 2 + 80, frontT1, frontT1 + 25, y + fh - 40, 12, "#1d1d1d", 0.3);
      y += fh + GAP;
    }
  } else {
    let s = at + GAP / 2;
    const ws = split(u.w - GAP, doorsOf(u), GAP);
    ws.forEach((dw, i) => {
      put("front", s, s + dw, frontT0, frontT1, y0 + (floor ? 0 : 0), u.h - GAP, f.color, f.rough, f.id);
      if (u.handle) {
        const hx = ws.length === 2 ? (i === 0 ? s + dw - 40 : s + 40) : s + dw - 40;
        const hy = u.kind === "wall" ? y0 + 40 : y0 + u.h - 200;
        put("handle", hx - 6, hx + 6, frontT1, frontT1 + 25, hy, 160, "#1d1d1d", 0.3);
      }
      s += dw + GAP;
    });
  }
  return out;
}

/** Every box of the design, plus the worktop over each run of floor units (not over tall units). */
export function boxes(d: Design, top = "marble"): Box[] {
  const out: Box[] = [];
  for (const p of d.placed) out.push(...unitBoxes(p.unit, p.wall, p.at, d.room));
  if (d.island) out.push(...unitBoxes(d.island, "island", 0, d.room));
  const tm = material(top);
  for (const wall of ["A", "B"] as const) {
    const runs = d.placed.filter((p) => p.wall === wall && p.unit.kind !== "wall" && p.unit.kind !== "tall").sort((a, b) => a.at - b.at);
    // one worktop piece per run of units standing next to each other
    let start = -1, end = -1, depth = 0;
    const flush = () => { if (start >= 0) {
      const y = PLINTH + 720;
      if (wall === "A") out.push({ unit: "top", part: "top", x: (start + end) / 2, z: (depth + TOP_OVER) / 2, y: y + TOP_T / 2, sx: end - start, sz: depth + TOP_OVER, sy: TOP_T, color: tm.color, rough: tm.rough, mat: tm.id });
      else out.push({ unit: "top", part: "top", x: (depth + TOP_OVER) / 2, z: (start + end) / 2, y: y + TOP_T / 2, sx: depth + TOP_OVER, sz: end - start, sy: TOP_T, color: tm.color, rough: tm.rough, mat: tm.id });
    } };
    for (const p of runs) {
      if (start >= 0 && p.at === end) { end += p.unit.w; depth = Math.max(depth, p.unit.d); }
      else { flush(); start = p.at; end = p.at + p.unit.w; depth = p.unit.d; }
    }
    flush();
  }
  return out;
}

/** Two boxes of different units that cut into each other (a test and the screen use it; empty = nothing clashes). */
export function clashes(bs: Box[]): string[] {
  const out: string[] = [];
  const solid = bs.filter((b) => b.part === "carcass");
  for (let i = 0; i < solid.length; i++) for (let j = i + 1; j < solid.length; j++) {
    const a = solid[i], b = solid[j];
    if (a.unit === b.unit) continue;
    const sep = (p: number, ps: number, q: number, qs: number) => Math.abs(p - q) * 2 >= ps + qs - 0.001;
    if (!(sep(a.x, a.sx, b.x, b.sx) || sep(a.y, a.sy, b.y, b.sy) || sep(a.z, a.sz, b.z, b.sz))) out.push(`${a.unit}×${b.unit}`);
  }
  return out;
}
