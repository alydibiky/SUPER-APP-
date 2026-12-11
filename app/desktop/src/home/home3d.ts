// Whole home, step 3 (Ali's OK 2026-12-11, HE2 + HR2 + HR3 in mockups/home_combined.html): the home in 3D.
// Plain numbers only (so tests can check them); Home3D.tsx draws them with three.js.
// - walls stand up from the plan with the doors' and windows' holes cut out exactly (above a door, below and above
//   a window), floors are the rooms' own shapes, furniture stands at its place and height;
// - doors open: a door leaf turns on its hinge (0–90°); a wardrobe's doors turn too and drawers slide out;
// - a door that would hit furniture on its side doesn't open, and says which piece is in the way;
// - walking: where you may stand (inside a room, not inside a wall or a piece of furniture).
// Millimetres; 3D x = plan x, 3D z = plan y, y up from the floor.

import { split } from "../studio/units";
import { footprint, isBoard, swingBoxes, unitsOf, type Furn } from "./furniture";
import { len, type Home, type Opening, type Pt, type Wall } from "./plan";

export const WALL_H = 2700;
export const LEAF_T = 40;
export const EYE = 1600;

/** One box. `ry` turns it about its own centre (radians, about y). */
export interface B3 { id: string; part: "wall" | "floor" | "glass" | "door" | "body" | "front" | "bought"; x: number; y: number; z: number; sx: number; sy: number; sz: number; ry: number; mat: string; of?: string }

const dir = (w: Wall) => { const L = len(w); return { L, ux: (w.b[0] - w.a[0]) / L, uy: (w.b[1] - w.a[1]) / L }; };

/** The pieces of one wall: [s0, s1, y0, y1] in the wall's own frame (s along it from a). Holes left for openings. */
export function wallPieces(w: Wall, os: Opening[], H = WALL_H): [number, number, number, number][] {
  const L = len(w);
  const out: [number, number, number, number][] = [];
  let s = 0;
  for (const o of [...os].sort((a, b) => a.at - b.at)) {
    const s0 = Math.max(s, o.at), s1 = Math.min(L, o.at + o.w);
    if (o.at > s) out.push([s, o.at, 0, H]);
    if (s1 > s0) {
      if (o.sill > 0) out.push([s0, s1, 0, Math.min(H, o.sill)]);
      if (o.sill + o.h < H) out.push([s0, s1, o.sill + o.h, H]);
    }
    s = Math.max(s, o.at + o.w);
  }
  if (s < L) out.push([s, L, 0, H]);
  return out.filter(([a, b, c, d]) => b > a && d > c);
}

/** The point at `s` along a wall. */
const at = (w: Wall, s: number): Pt => { const { ux, uy } = dir(w); return [w.a[0] + ux * s, w.a[1] + uy * s]; };

/** Which side a door opens to: +1 = left of the wall's direction (a → b), −1 = right. */
export const side = (o: Opening) => (o.swing === "right" ? -1 : 1);

/** A door leaf at `angle` degrees (0 = shut, 90 = wide open): its centre and turn. The hinge is at the opening's start. */
export function leaf(w: Wall, o: Opening, angle: number): { x: number; z: number; ry: number; hinge: Pt; tip: Pt } {
  const { ux, uy } = dir(w);
  const hinge = at(w, o.at);
  const a = (angle * Math.PI) / 180 * side(o);
  // turn the wall direction by `a` towards the opening side (left normal = (-uy, ux) on the plan)
  const dx = ux * Math.cos(a) - uy * Math.sin(a), dy = uy * Math.cos(a) + ux * Math.sin(a);
  const tip: Pt = [hinge[0] + dx * o.w, hinge[1] + dy * o.w];
  return { x: (hinge[0] + tip[0]) / 2, z: (hinge[1] + tip[1]) / 2, ry: -Math.atan2(dy, dx), hinge, tip };
}

const hit = (a: number[], b: number[]) => a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3];
/** The piece of furniture in a door's way on the side it opens to (null = it opens). */
export function doorBlockedBy(h: Home, o: Opening): string | null {
  const w = h.walls.find((x) => x.id === o.wall);
  if (!w || o.kind !== "door") return null;
  const [left, right] = swingBoxes(w, o.at, o.w);
  const box = side(o) === 1 ? left : right;
  return (h.furniture ?? []).find((f) => hit(footprint(f), box))?.id ?? null;
}

/** Floors: each room cut by its own corner lines into rectangles inside it (exact for 0/90° rooms). */
export function floorRects(poly: Pt[]): [number, number, number, number][] {
  const xs = [...new Set(poly.map((q) => q[0]))].sort((a, b) => a - b), ys = [...new Set(poly.map((q) => q[1]))].sort((a, b) => a - b);
  const inP = (x: number, y: number) => { let c = false; for (let i = 0, j = poly.length - 1; i < poly.length; j = i++) { const [xi, yi] = poly[i], [xj, yj] = poly[j]; if ((yi > y) !== (yj > y) && x < ((xj - xi) * (y - yi)) / (yj - yi) + xi) c = !c; } return c; };
  const out: [number, number, number, number][] = [];
  for (let i = 1; i < xs.length; i++) for (let j = 1; j < ys.length; j++) if (inP((xs[i - 1] + xs[i]) / 2, (ys[j - 1] + ys[j]) / 2)) out.push([xs[i - 1], ys[j - 1], xs[i], ys[j]]);
  return out;
}

/** The fronts of a board-made piece that open: doors turn on a hinge, drawers slide. In the piece's own frame:
 *  s along its width from the left, the front face at depth d. */
export function frontsOf(f: Furn): { id: string; s0: number; s1: number; y0: number; y1: number; how: "hinge-left" | "hinge-right" | "slide" }[] {
  const out: { id: string; s0: number; s1: number; y0: number; y1: number; how: "hinge-left" | "hinge-right" | "slide" }[] = [];
  if (f.kind === "wardrobe" || f.kind === "tv") {
    let s = 0;
    for (const u of unitsOf(f)) {
      const plinth = f.kind === "tv" ? 0 : 0;
      if (u.kind === "drawers") {
        let y = plinth + 3;
        split(u.h - 3, u.drawers, 3).forEach((fh, i) => { out.push({ id: `${u.id}.dr${i + 1}`, s0: s + 1.5, s1: s + u.w - 1.5, y0: y, y1: y + fh, how: "slide" }); y += fh + 3; });
      } else {
        const ws = split(u.w - 3, u.w <= 600 ? 1 : 2, 3);
        let x = s + 1.5;
        ws.forEach((dw, i) => { out.push({ id: `${u.id}.d${i + 1}`, s0: x, s1: x + dw, y0: plinth, y1: plinth + u.h - 3, how: ws.length === 2 && i === 1 ? "hinge-right" : "hinge-left" }); x += dw + 3; });
      }
      s += u.w;
    }
  }
  return out;
}

/** Plan point of a piece's own (s, t) — s along its width, t from its back (0) to its front (d) — after its turn. */
export function piecePoint(f: Furn, s: number, t: number): Pt {
  const [x0, y0, x1, y1] = footprint(f);
  switch (f.rot) {
    case 0: return [x0 + s, y0 + t];         // back along the top edge, front facing down the plan
    case 90: return [x1 - t, y0 + s];        // back on the right
    case 180: return [x1 - s, y1 - t];       // back along the bottom
    default: return [x0 + t, y1 - s];        // 270: back on the left
  }
}
const rotOf = (f: Furn) => (-f.rot * Math.PI) / 180;

/** Every box of the home. `open`: door / front id → 0…1 (how far open). */
export function homeBoxes(h: Home, open: Record<string, number> = {}): B3[] {
  const out: B3[] = [];
  const H = Math.max(WALL_H, ...h.rooms.map((r) => r.ceiling ?? WALL_H));
  for (const w of h.walls) {
    const { ux, uy } = dir(w);
    const ry = -Math.atan2(uy, ux);
    const os = h.openings.filter((o) => o.wall === w.id);
    wallPieces(w, os, H).forEach(([s0, s1, y0, y1], i) => {
      const c = at(w, (s0 + s1) / 2);
      out.push({ id: `${w.id}.${i + 1}`, part: "wall", x: c[0], y: (y0 + y1) / 2, z: c[1], sx: s1 - s0, sy: y1 - y0, sz: w.t, ry, mat: "wall", of: w.id });
    });
    for (const o of os) {
      if (o.kind === "window") {
        const c = at(w, o.at + o.w / 2);
        out.push({ id: o.id, part: "glass", x: c[0], y: o.sill + o.h / 2, z: c[1], sx: o.w, sy: o.h, sz: 12, ry, mat: "glass", of: o.id });
      } else {
        const blocked = doorBlockedBy(h, o);
        const ang = blocked ? 0 : 90 * Math.min(1, Math.max(0, open[o.id] ?? 0));
        const L = leaf(w, o, ang);
        out.push({ id: o.id, part: "door", x: L.x, y: o.h / 2, z: L.z, sx: o.w, sy: o.h, sz: LEAF_T, ry: L.ry, mat: "door", of: o.id });
      }
    }
  }
  for (const r of h.rooms) floorRects(r.poly).forEach(([x0, y0, x1, y1], i) => out.push({ id: `${r.id}.f${i + 1}`, part: "floor", x: (x0 + x1) / 2, y: -10, z: (y0 + y1) / 2, sx: x1 - x0, sy: 20, sz: y1 - y0, ry: 0, mat: r.floor ?? "floorOak", of: r.id }));
  for (const f of h.furniture ?? []) {
    const [x0, y0, x1, y1] = footprint(f);
    const ry = rotOf(f);
    if (!isBoard(f.kind)) { out.push({ id: f.id, part: "bought", x: (x0 + x1) / 2, y: f.h / 2, z: (y0 + y1) / 2, sx: f.w, sy: f.h, sz: f.d, ry, mat: f.kind, of: f.id }); continue; }
    const fronts = frontsOf(f);
    const bodyD = fronts.length ? f.d - 18 : f.d;
    const bc = piecePoint(f, f.w / 2, bodyD / 2);
    out.push({ id: f.id, part: "body", x: bc[0], y: f.h / 2, z: bc[1], sx: f.w, sy: f.h, sz: bodyD, ry, mat: f.carcass, of: f.id });
    for (const fr of fronts) {
      const k = Math.min(1, Math.max(0, open[fr.id] ?? 0));
      const fw = fr.s1 - fr.s0;
      if (fr.how === "slide") {
        const c = piecePoint(f, (fr.s0 + fr.s1) / 2, f.d - 9 + k * 0.7 * bodyD);
        out.push({ id: fr.id, part: "front", x: c[0], y: (fr.y0 + fr.y1) / 2, z: c[1], sx: fw, sy: fr.y1 - fr.y0, sz: 18, ry, mat: f.front, of: f.id });
      } else {
        // the door turns outwards on its hinge edge (left or right), up to 90°
        const a = (k * Math.PI) / 2 * (fr.how === "hinge-left" ? 1 : -1);
        const hs = fr.how === "hinge-left" ? fr.s0 : fr.s1;
        const ms = hs + (fr.how === "hinge-left" ? 1 : -1) * (fw / 2) * Math.cos(a), mt = f.d - 9 + (fw / 2) * Math.abs(Math.sin(a));
        const c = piecePoint(f, ms, mt);
        out.push({ id: fr.id, part: "front", x: c[0], y: (fr.y0 + fr.y1) / 2, z: c[1], sx: fw, sy: fr.y1 - fr.y0, sz: 18, ry: ry + (fr.how === "hinge-left" ? -a : -a), mat: f.front, of: f.id });
      }
    }
  }
  return out;
}

/** Walking (HR3): may a person (a circle of `r` mm) stand at this plan point? In a room, clear of walls and furniture. */
export function canStand(h: Home, p: Pt, r = 200): boolean {
  const inRoom = h.rooms.some((room) => floorRects(room.poly).some(([x0, y0, x1, y1]) => p[0] >= x0 && p[0] <= x1 && p[1] >= y0 && p[1] <= y1));
  if (!inRoom) return false;
  for (const w of h.walls) {
    // distance from the wall's centre line, but a door's opening lets you through
    const { L, ux, uy } = dir(w);
    const s = (p[0] - w.a[0]) * ux + (p[1] - w.a[1]) * uy;
    if (s <= -w.t / 2 - r || s >= L + w.t / 2 + r) continue; // touching the end is fine, like touching the side
    const d = Math.abs((p[0] - w.a[0]) * -uy + (p[1] - w.a[1]) * ux);
    if (d >= w.t / 2 + r) continue;
    const door = h.openings.some((o) => o.wall === w.id && o.kind === "door" && s >= o.at + r && s <= o.at + o.w - r);
    if (!door) return false;
  }
  for (const f of h.furniture ?? []) { const [x0, y0, x1, y1] = footprint(f); if (p[0] > x0 - r && p[0] < x1 + r && p[1] > y0 - r && p[1] < y1 + r) return false; }
  return true;
}

/** Where the walk starts: the middle of the biggest room's biggest floor rectangle (or the nearest free spot). */
export function walkStart(h: Home): Pt | null {
  const rects = h.rooms.flatMap((r) => floorRects(r.poly)).sort((a, b) => (b[2] - b[0]) * (b[3] - b[1]) - (a[2] - a[0]) * (a[3] - a[1]));
  for (const [x0, y0, x1, y1] of rects) for (let k = 0; k <= 8; k++) for (const [fx, fy] of [[0.5, 0.5], [0.3, 0.5], [0.7, 0.5], [0.5, 0.3], [0.5, 0.7], [0.25, 0.25], [0.75, 0.75], [0.25, 0.75], [0.75, 0.25]]) {
    const p: Pt = [Math.round(x0 + (x1 - x0) * fx), Math.round(y0 + (y1 - y0) * fy)];
    if (canStand(h, p)) return p;
  }
  return null;
}

/** Which way to face when the walk starts: the direction (of 8) with the longest free walk ahead (radians; 0 = up the plan). */
export function walkFacing(h: Home, p: Pt): number {
  let best = 0, far = -1;
  for (let k = 0; k < 8; k++) {
    const yaw = (k * Math.PI) / 4;
    let d = 0;
    while (d < 20_000 && canStand(h, [p[0] + Math.sin(yaw) * (d + 100), p[1] - Math.cos(yaw) * (d + 100)])) d += 100;
    if (d > far) { far = d; best = yaw; }
  }
  return best;
}

/** "Render this room" (HR1): stand 600 mm in from the room's corner that sees the most of it, looking across to the far
 *  corner at eye height. Falls back to the walk start rules when that spot is taken (furniture). */
export function roomCamera(h: Home, roomId: string): { at: Pt; look: Pt } | null {
  const room = h.rooms.find((r) => r.id === roomId);
  if (!room) return null;
  const rects = floorRects(room.poly);
  if (!rects.length) return null;
  const xs = room.poly.map((p) => p[0]), ys = room.poly.map((p) => p[1]);
  const [cx, cy] = [(Math.min(...xs) + Math.max(...xs)) / 2, (Math.min(...ys) + Math.max(...ys)) / 2];
  let best: { at: Pt; look: Pt; d: number } | null = null;
  for (const c of room.poly) {
    for (const inset of [600, 900, 1200]) {
      const ax = c[0] + Math.sign(cx - c[0]) * inset, ay = c[1] + Math.sign(cy - c[1]) * inset;
      const at: Pt = [Math.round(ax), Math.round(ay)];
      if (!canStand(h, at) || !rects.some(([x0, y0, x1, y1]) => at[0] >= x0 && at[0] <= x1 && at[1] >= y0 && at[1] <= y1)) continue;
      // look at the room's corner farthest from here
      const far = room.poly.reduce((f, q) => (Math.hypot(q[0] - at[0], q[1] - at[1]) > Math.hypot(f[0] - at[0], f[1] - at[1]) ? q : f), room.poly[0]);
      const d = Math.hypot(far[0] - at[0], far[1] - at[1]);
      if (!best || d > best.d) best = { at, look: far, d };
      break;
    }
  }
  if (best) return { at: best.at, look: best.look };
  // every corner is taken: the freest spot inside this room
  for (const [x0, y0, x1, y1] of rects) for (const [fx, fy] of [[0.5, 0.5], [0.3, 0.3], [0.7, 0.7], [0.3, 0.7], [0.7, 0.3]]) {
    const at: Pt = [Math.round(x0 + (x1 - x0) * fx), Math.round(y0 + (y1 - y0) * fy)];
    if (canStand(h, at)) return { at, look: [cx === at[0] && cy === at[1] ? cx + 1000 : cx, cy] };
  }
  return null;
}
