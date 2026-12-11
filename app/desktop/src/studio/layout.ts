// Design studio: the room and where each unit stands (KS1 draw + drag, KS2 say it → the AI's layout, checked here).
// Walls: A runs along x from the corner, B along y from the same corner (an L). A "line" kitchen uses wall A only.
// Units stand on a wall, one after the other from the corner; code checks every one fits to the millimetre.
import { newUnit, unitProblems, type Unit, type UnitKind } from "./units";

export interface Room { a: number; b: number; shape: "line" | "L" }
export interface Placed { unit: Unit; wall: "A" | "B"; at: number }   // at = mm from the corner to the unit's near side
export interface Design { room: Room; placed: Placed[]; island: Unit | null; title: string }

const floorKinds: UnitKind[] = ["base", "sink", "drawers", "tall"];
const isFloor = (u: Unit) => floorKinds.includes(u.kind);

/** Units that stand at this level: the floor (base, sink, drawers, tall) or the upper level (wall units and tall). */
const atLevel = (u: Unit, floor: boolean) => (floor ? isFloor(u) : !isFloor(u) || u.kind === "tall");
/** Where a wall-B unit (of this level, this deep) may start: past every wall-A unit of the same level that stands
 *  within its depth of the corner. Exact: the two only meet when each reaches into the other's depth. */
export function cornerOf(d: Design, floor: boolean, depth = 560): number {
  const into = d.placed.filter((p) => p.wall === "A" && atLevel(p.unit, floor) && p.at < depth);
  return into.length ? Math.max(...into.map((p) => p.unit.d)) : 0;
}
const startOnB = (d: Design, u: Unit) =>
  Math.max(atLevel(u, true) ? cornerOf(d, true, u.d) : 0, atLevel(u, false) ? cornerOf(d, false, u.d) : 0);
/** A wall-A unit and a wall-B unit of the same level clash when each reaches into the other's depth. */
export function cornerClash(a: Placed, b: Placed): boolean {
  const same = (atLevel(a.unit, true) && atLevel(b.unit, true)) || (atLevel(a.unit, false) && atLevel(b.unit, false));
  return same && a.at < b.unit.d && b.at < a.unit.d;
}

/** Put units on a wall one after the other from the corner (or after the corner units of wall A). */
export function line(d: Design, wall: "A" | "B", units: Unit[]): Design {
  const out: Placed[] = d.placed.filter((p) => p.wall !== wall || !units.some((u) => isFloor(u) === isFloor(p.unit)));
  const base = { ...d, placed: out };
  let atF = 0, atW = 0;
  for (const u of units) {
    const min = wall === "B" ? startOnB(base, u) : 0; // clear of wall A's units in the corner
    if (u.kind === "tall") { const at = Math.max(atF, atW, min); out.push({ unit: u, wall, at }); atF = atW = at + u.w; } // floor to ceiling
    else if (isFloor(u)) { const at = Math.max(atF, min); out.push({ unit: u, wall, at }); atF = at + u.w; }
    else { const at = Math.max(atW, min); out.push({ unit: u, wall, at }); atW = at + u.w; }
  }
  return { ...base, placed: out };
}

/** Every problem with a design; empty = it fits. Each says what to change. */
export function designProblems(d: Design): string[] {
  const p: string[] = [];
  const { a, b, shape } = d.room;
  if (!Number.isInteger(a) || !Number.isInteger(b) || a < 600 || b < (shape === "L" ? 600 : 0) || a > 12_000 || b > 12_000) p.push("room_sizes");
  for (const x of d.placed) {
    for (const q of unitProblems(x.unit)) p.push(`${x.unit.id}: ${q}`);
    if (x.wall === "B" && shape !== "L") p.push(`${x.unit.id}: wall_B_only_in_L`);
    const len = x.wall === "A" ? a : b;
    if (!Number.isInteger(x.at) || x.at < 0) p.push(`${x.unit.id}: position`);
    if (x.at + x.unit.w > len) p.push(`${x.unit.id}: past_the_wall_end by ${x.at + x.unit.w - len} mm`);
  }
  // no two units of the same level overlap on one wall; on B, none inside the corner
  for (const wall of ["A", "B"] as const) for (const floor of [true, false]) {
    const row = d.placed.filter((x) => x.wall === wall && (isFloor(x.unit) === floor || x.unit.kind === "tall")).sort((x, y) => x.at - y.at);
    for (let i = 1; i < row.length; i++) if (row[i - 1].at + row[i - 1].unit.w > row[i].at) p.push(`${row[i - 1].unit.id} and ${row[i].unit.id} overlap`);
    if (wall === "B") for (const b of row) for (const a of d.placed.filter((x) => x.wall === "A")) {
      if (cornerClash(a, b)) p.push(`${b.unit.id}: inside_the_corner (it meets ${a.unit.id}; start at ${a.unit.d} mm or more)`);
    }
  }
  const ids = d.placed.map((x) => x.unit.id).concat(d.island ? [d.island.id] : []);
  if (new Set(ids).size !== ids.length) p.push("ids_not_unique");
  if (d.island) for (const q of unitProblems(d.island)) p.push(`island: ${q}`);
  return [...new Set(p)];
}

/** Free wall left at the floor level (for "fits exactly" lines). */
export function freeOnWall(d: Design, wall: "A" | "B", floor = true): number {
  const len = wall === "A" ? d.room.a : d.room.b;
  const row = d.placed.filter((x) => x.wall === wall && isFloor(x.unit) === floor);
  const start = wall === "B" ? cornerOf(d, floor) : 0;
  return len - start - row.reduce((s, x) => s + x.unit.w, 0);
}

/** The AI's answer format for "L-shaped kitchen 3.2 × 2.4 m with an island" (KS2). Anything else is refused. */
export interface AiDesign { room: { a: number; b: number; shape?: "line" | "L" }; wallA: AiUnit[]; wallB?: AiUnit[]; island?: AiUnit | null; title?: string }
export interface AiUnit { kind: UnitKind; w: number; h?: number; d?: number; shelves?: number; drawers?: number; front?: string; carcass?: string }

/** Turn the AI's answer into a design and check it; the problems go back to the AI to fix (it never reaches Ali wrong). */
export function fromAi(x: AiDesign): { design: Design | null; problems: string[] } {
  const kinds: UnitKind[] = ["base", "sink", "drawers", "wall", "tall"];
  const bad = (u: AiUnit) => !kinds.includes(u.kind) || !Number.isInteger(u.w);
  const all = [...(x.wallA ?? []), ...(x.wallB ?? []), ...(x.island ? [x.island] : [])];
  if (!x.room || !Array.isArray(x.wallA)) return { design: null, problems: ["format"] };
  if (all.some(bad)) return { design: null, problems: ["unit_kind_or_width"] };
  const mk = (u: AiUnit) => newUnit(u.kind, u.w, Object.fromEntries(Object.entries({ h: u.h, d: u.d, shelves: u.shelves, drawers: u.drawers, front: u.front, carcass: u.carcass }).filter(([, v]) => v !== undefined)));
  let d: Design = { room: { a: x.room.a, b: x.room.b, shape: x.room.shape ?? (x.wallB?.length ? "L" : "line") }, placed: [], island: x.island ? mk(x.island) : null, title: x.title ?? "" };
  d = line(d, "A", x.wallA.map(mk));
  if (x.wallB?.length) d = line(d, "B", x.wallB.map(mk));
  const problems = designProblems(d);
  return { design: problems.length ? null : d, problems };
}

/** The agreed example: L-shaped 3.2 × 2.4 m, 600 + 800 + 600 + 600 + 600 on wall A, three 600s on wall B, an island. */
export function example(): Design {
  const r = fromAi({ room: { a: 3200, b: 2400, shape: "L" }, title: "L-shaped kitchen",
    wallA: [{ kind: "sink", w: 600 }, { kind: "drawers", w: 800 }, { kind: "base", w: 600 }, { kind: "base", w: 600 }, { kind: "base", w: 600 },
      { kind: "wall", w: 600 }, { kind: "wall", w: 800 }, { kind: "wall", w: 600 }],
    wallB: [{ kind: "base", w: 600 }, { kind: "base", w: 600 }, { kind: "tall", w: 600 }],
    island: { kind: "drawers", w: 1200, d: 600 } });
  if (!r.design) throw new Error("example: " + r.problems.join(", "));
  return r.design;
}
