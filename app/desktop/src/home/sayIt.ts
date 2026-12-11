// Whole home step 6 (Ali's OK 2026-12-11, HV2 + HV3 in mockups/home_combined.html).
// HV3 "say it": Ali says "3-bedroom flat 12 × 10 m"; the laptop's model proposes rooms as rectangles; CODE checks them
// (whole mm, inside the outline, no overlaps, the rooms fill the outline exactly, doors only where two rooms share a
// wall) and a plan with problems goes back to the model with the exact problems, up to 3 tries; then Ali adjusts it.
// HV2 "trace a picture": a photo of a plan under the drawing; Ali clicks two points and types their real length; code
// works out the picture's scale (mm per pixel) so walls drawn over it have real sizes.

import type { Msg } from "../studio/ai";
import { parseDesign } from "../studio/ai";
import { areaMm2, roomsOverlap, wallsOf, type Home, type Opening, type Pt, type Room } from "./plan";

export const HOME_SYSTEM = `You plan homes. Answer with ONE JSON object and nothing else:
{"title": "...", "outline": {"w": <width mm>, "d": <depth mm>},
 "rooms": [{"name": "...", "x": <mm from the left>, "y": <mm from the top>, "w": <width mm>, "d": <depth mm>}],
 "doors": [{"between": ["<room name>", "<room name>"]}]}
Rules: whole millimetres (multiples of 50); every room a rectangle at least 1500 × 1500; rooms never overlap and together
fill the outline exactly (no gaps); x + w ≤ outline w and y + d ≤ outline d; a hall or corridor connects the rooms;
every room has a door to a room it shares a wall with. Use the person's own words for room names (Arabic or English).`;

const DIGITS: Record<string, string> = { "٠": "0", "١": "1", "٢": "2", "٣": "3", "٤": "4", "٥": "5", "٦": "6", "٧": "7", "٨": "8", "٩": "9", "۰": "0", "۱": "1", "۲": "2", "۳": "3", "۴": "4", "۵": "5", "۶": "6", "۷": "7", "۸": "8", "۹": "9", "٫": ".", "،": "," };

/** "12 × 10 m", "12x10", "١٢ × ١٠ متر", "12 by 10 metres", "1200 x 1000 cm" → [12000, 10000] mm; null if none said. */
export function outlineFromText(text: string): [number, number] | null {
  const t = [...text.normalize("NFKC")].map((c) => DIGITS[c] ?? c).join("").replace(/[‎‏‪-‮⁦-⁩]/g, "").toLowerCase();
  const m = /(\d+(?:[.,]\d+)?)\s*(m|cm|mm|متر|م)?\s*(?:x|×|\*|by|في|ف|على)\s*(\d+(?:[.,]\d+)?)\s*(m\b|metres?|meters?|cm|mm|متر|م)?/.exec(t);
  if (!m) return null;
  const a = Number(m[1].replace(",", ".")), b = Number(m[3].replace(",", "."));
  const unit = (m[4] ?? m[2] ?? "m").replace(/s$/, "");
  const k = unit.startsWith("cm") ? 10 : unit.startsWith("mm") ? 1 : 1000;
  // plain numbers under 100 are metres ("12 x 10"); 100 and more with no unit are taken as centimetres? no: as mm
  const kk = m[4] || m[2] ? k : a < 100 && b < 100 ? 1000 : 1;
  const w = Math.round(a * kk), d = Math.round(b * kk);
  return w >= 2000 && d >= 2000 && w <= 100_000 && d <= 100_000 ? [w, d] : null;
}

export function homeMessages(text: string, last?: { answer: string; problems: string[] }): Msg[] {
  const m: Msg[] = [{ role: "system", content: HOME_SYSTEM }, { role: "user", content: text.trim() }];
  if (last) { m.push({ role: "assistant", content: last.answer }); m.push({ role: "user", content: `That plan doesn't fit: ${last.problems.join("; ")}. Fix it and answer with the whole JSON again.` }); }
  return m;
}

export interface AiHome { title?: string; outline?: { w?: number; d?: number }; rooms?: { name?: string; x?: number; y?: number; w?: number; d?: number }[]; doors?: { between?: string[] }[] }

/** The model's plan → a checked Home, or the exact problems (for the model to fix). `want` = the outline Ali said. */
export function homeFromAi(x: AiHome | null, want: [number, number] | null): { home: Home | null; problems: string[] } {
  const p: string[] = [];
  if (!x || !Array.isArray(x.rooms) || x.rooms.length === 0) return { home: null, problems: ["no rooms"] };
  const W = want?.[0] ?? x.outline?.w ?? 0, D = want?.[1] ?? x.outline?.d ?? 0;
  if (want && (x.outline?.w !== want[0] || x.outline?.d !== want[1])) p.push(`the outline must be ${want[0]} × ${want[1]} mm as asked`);
  if (!(W > 0 && D > 0)) p.push("the outline needs a width and a depth");
  const rooms: Room[] = [];
  const names = new Set<string>();
  x.rooms.forEach((r, i) => {
    const name = (r.name ?? "").trim();
    const [rx, ry, rw, rd] = [r.x, r.y, r.w, r.d];
    if (!name) p.push(`room ${i + 1} needs a name`);
    else if (names.has(name.toLowerCase())) p.push(`two rooms are called ${name}`);
    names.add(name.toLowerCase());
    if (![rx, ry, rw, rd].every((v) => Number.isInteger(v))) { p.push(`${name || `room ${i + 1}`}: whole millimetres`); return; }
    if (rw! < 1500 || rd! < 1500) p.push(`${name}: at least 1500 × 1500`);
    if (rx! < 0 || ry! < 0 || rx! + rw! > W || ry! + rd! > D) p.push(`${name}: outside the outline`);
    rooms.push({ id: `r${rooms.length + 1}`, name, poly: [[rx!, ry!], [rx! + rw!, ry!], [rx! + rw!, ry! + rd!], [rx!, ry! + rd!]] });
  });
  for (let i = 0; i < rooms.length; i++) for (let j = i + 1; j < rooms.length; j++) if (roomsOverlap(rooms[i].poly, rooms[j].poly)) p.push(`${rooms[i].name} and ${rooms[j].name} overlap`);
  const used = rooms.reduce((s, r) => s + areaMm2(r.poly), 0);
  if (W > 0 && D > 0 && used !== W * D && !p.some((q) => q.includes("overlap"))) p.push(`the rooms fill ${(used / 1e6).toFixed(2)} m² of the ${((W * D) / 1e6).toFixed(2)} m² outline: no gaps`);
  if (p.length) return { home: null, problems: [...new Set(p)] };
  const walls = wallsOf(rooms, 150);
  const openings: Opening[] = [];
  for (const dr of x.doors ?? []) {
    const [a, b] = (dr.between ?? []).map((n) => rooms.find((r) => r.name.toLowerCase() === String(n).trim().toLowerCase()));
    if (!a || !b) { p.push(`a door between ${(dr.between ?? []).join(" and ")}: no such room`); continue; }
    const seg = shared(a.poly, b.poly);
    if (!seg || seg.len < 1000) { p.push(`${a.name} and ${b.name} don't share a wall long enough for a door`); continue; }
    // the door in the middle of the shared part, on the wall that holds it
    const w = walls.find((wl) => onSeg(wl.a, wl.b, seg.mid));
    if (!w) { p.push(`${a.name} and ${b.name}: no wall at their shared side`); continue; }
    const L = Math.abs(w.b[0] - w.a[0]) + Math.abs(w.b[1] - w.a[1]);
    const s = Math.abs(seg.mid[0] - w.a[0]) + Math.abs(seg.mid[1] - w.a[1]);
    openings.push({ id: `d${openings.length + 1}`, wall: w.id, kind: "door", at: Math.max(0, Math.min(L - 800, Math.round(s - 400))), w: 800, h: 2100, sill: 0, swing: "left" });
  }
  if (p.length) return { home: null, problems: [...new Set(p)] };
  return { home: { title: (x.title ?? "").trim() || "Home", rooms, walls, openings }, problems: [] };
}
const onSeg = (a: Pt, b: Pt, q: Pt) => (a[0] === b[0] ? q[0] === a[0] && q[1] >= Math.min(a[1], b[1]) && q[1] <= Math.max(a[1], b[1]) : q[1] === a[1] && q[0] >= Math.min(a[0], b[0]) && q[0] <= Math.max(a[0], b[0]));
/** The longest straight part two rectangles share (on a common side), or null. */
function shared(p: Pt[], q: Pt[]): { len: number; mid: Pt } | null {
  const box = (r: Pt[]) => [Math.min(...r.map((v) => v[0])), Math.min(...r.map((v) => v[1])), Math.max(...r.map((v) => v[0])), Math.max(...r.map((v) => v[1]))];
  const [a0, a1, a2, a3] = box(p), [b0, b1, b2, b3] = box(q);
  if (a2 === b0 || b2 === a0) { const x = a2 === b0 ? a2 : a0; const lo = Math.max(a1, b1), hi = Math.min(a3, b3); return hi > lo ? { len: hi - lo, mid: [x, (lo + hi) / 2] } : null; }
  if (a3 === b1 || b3 === a1) { const y = a3 === b1 ? a3 : a1; const lo = Math.max(a0, b0), hi = Math.min(a2, b2); return hi > lo ? { len: hi - lo, mid: [(lo + hi) / 2, y] } : null; }
  return null;
}

export const readHome = (answer: string) => parseDesign(answer) as unknown as AiHome | null;

/** HV2: the picture's scale from two clicked points (picture pixels) and the real length between them (mm). */
export function scaleFrom(a: Pt, b: Pt, mm: number): number | null {
  const px = Math.hypot(b[0] - a[0], b[1] - a[1]);
  if (!(px >= 10) || !(mm >= 100) || !Number.isFinite(mm)) return null;
  return mm / px;
}

/** The agreed example as the model would answer "3-bedroom flat 12 × 10 m" (preview, and a test). */
export const PREVIEW_HOME = `{"title":"3-bedroom flat","outline":{"w":12000,"d":10000},
 "rooms":[{"name":"Living","x":0,"y":0,"w":6000,"d":5000},{"name":"Kitchen","x":6000,"y":0,"w":4000,"d":3500},{"name":"Bath","x":10000,"y":0,"w":2000,"d":3500},
 {"name":"Hall","x":6000,"y":3500,"w":6000,"d":1500},{"name":"Bedroom 1","x":0,"y":5000,"w":4500,"d":5000},{"name":"Bedroom 2","x":4500,"y":5000,"w":4000,"d":5000},{"name":"Bedroom 3","x":8500,"y":5000,"w":3500,"d":5000}],
 "doors":[{"between":["Living","Hall"]},{"between":["Hall","Kitchen"]},{"between":["Hall","Bath"]},{"between":["Hall","Bedroom 2"]},{"between":["Hall","Bedroom 3"]},{"between":["Living","Bedroom 1"]}]}`;
