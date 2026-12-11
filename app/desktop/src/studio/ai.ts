// Design studio KS2: what the laptop's model is told, and how its answer is read. The model only proposes; the
// layout is checked by `fromAi` (layout.ts) and a layout that doesn't fit goes back with its exact problems.
import { allMaterials, isMaterial, material, MATERIALS } from "./units";
import type { AiDesign } from "./layout";

export interface Msg { role: "system" | "user" | "assistant"; content: string }

const fronts = MATERIALS.filter((m) => m.use === "front").map((m) => `${m.id} (${m.name})`).join(", ");
const boards = MATERIALS.filter((m) => m.use === "board").map((m) => `${m.id} (${m.name})`).join(", ");

export const SYSTEM = `You design fitted kitchens and furniture made from boards. Answer with ONE JSON object and nothing else:
{"title": "...", "room": {"a": <wall A length mm>, "b": <wall B length mm, 0 for one wall>, "shape": "line" | "L"},
 "wallA": [units from the corner], "wallB": [units from the corner], "island": <unit or null>,
 "front": "<front material id>", "carcass": "<board id>"}
A unit: {"kind": "base" | "sink" | "drawers" | "wall" | "tall", "w": <width mm>, "drawers": <1-6, drawers only>, "shelves": <0-8>}
Rules: whole millimetres; every width 150-1200 (common: 300, 400, 450, 500, 600, 800, 900, 1000); base, sink and drawers
units stand on the floor (720 high, 560 deep); wall units hang above (720 high, 320 deep); tall units go floor to ceiling
(2100 high, 560 deep). On each wall the units of one level must not pass the wall's end; fill the wall as closely as you
can. On wall B the first floor unit starts after the 560 mm corner. Put the sink under a window if one is said.
Front materials: ${fronts}. Carcass boards: ${boards}. Use the person's words for materials and colours.`;

/** The messages for a request, and (after a layout that didn't fit) the problems, so the model fixes them. */
export function designMessages(text: string, last?: { answer: string; problems: string[] }): Msg[] {
  const m: Msg[] = [{ role: "system", content: SYSTEM }, { role: "user", content: text.trim() }];
  if (last) {
    m.push({ role: "assistant", content: last.answer });
    m.push({ role: "user", content: `That layout doesn't fit: ${last.problems.join("; ")}. Fix it and answer with the whole JSON again.` });
  }
  return m;
}

/** The first whole JSON object in the answer (the model may add words around it or a code fence); null if none. */
export function parseDesign(answer: string): (AiDesign & { front?: string; carcass?: string }) | null {
  const s = answer.indexOf("{");
  if (s < 0) return null;
  let depth = 0, inStr = false, esc = false;
  for (let i = s; i < answer.length; i++) {
    const c = answer[i];
    if (inStr) { if (esc) esc = false; else if (c === "\\") esc = true; else if (c === '"') inStr = false; continue; }
    if (c === '"') inStr = true;
    else if (c === "{") depth++;
    else if (c === "}" && --depth === 0) {
      try { const v = JSON.parse(answer.slice(s, i + 1)); return v && typeof v === "object" ? v : null; } catch { return null; }
    }
  }
  return null;
}

/** RM3: "walnut doors and white marble" → the model picks only from the library (Ali's own materials included). */
export function materialMessages(text: string): Msg[] {
  const list = (use: string) => allMaterials().filter((m) => m.use === use).map((m) => `${m.id} (${m.name})`).join(", ");
  const sys = `Pick materials for a fitted kitchen from this library ONLY. Answer with ONE JSON object and nothing else:
{"front": "<id or null>", "carcass": "<id or null>", "top": "<id or null>", "handles": true | false | null}
Doors and fronts: ${list("front")}. Cupboard boards: ${list("board")}. Worktops: ${list("top")}.
Use null for anything the person didn't mention. Never invent an id.`;
  return [{ role: "system", content: sys }, { role: "user", content: text.trim() }];
}
export interface MaterialPick { front: string | null; carcass: string | null; top: string | null; handles: boolean | null }
/** The model's pick, kept only where each id is in the library for that use (anything else becomes null). */
export function parseMaterials(answer: string): MaterialPick | null {
  const v = parseDesign(answer) as Record<string, unknown> | null;
  if (!v) return null;
  const ok = (x: unknown, use: string) => (typeof x === "string" && isMaterial(x) && material(x).use === use ? x : null);
  const pick = { front: ok(v.front, "front"), carcass: ok(v.carcass, "board"), top: ok(v.top, "top"), handles: typeof v.handles === "boolean" ? v.handles : null };
  return pick.front || pick.carcass || pick.top || pick.handles !== null ? pick : null;
}
