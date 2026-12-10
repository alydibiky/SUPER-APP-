// Handwriting → typed text (PDF app, combined page U7): pure helpers, tested in tests/ink.test.ts.
// 1. strokes written close together, one after another, join ONE ink mark (a word is many strokes);
// 2. a finished ink mark is drawn black on white as a picture for the Photos model to read;
// 3. its typed reading becomes a "Handwritten" note beside the nearest sentence (the ink stays on the page).
import type { Mark, Note, PageLayout, Sentence } from "./pdf";
import { markBox } from "./pdf";

/** The Draw tool's pen colours (blue, black, red, green): the toolbar and the ink's "Change colour" both use these. */
export const DRAW_COLORS = ["#1d4ed8", "#111827", "#dc2626", "#15803d"] as const;
export const DRAW_COLOR_NAMES = ["blue", "black", "red", "green"] as const;

/** A new stroke joins the last ink mark when it is on the same page, the same colour, within this many ms… */
export const JOIN_MS = 2500;
/** …and starts within this many points of that mark's box. */
export const JOIN_PT = 36;

/** Add a finished stroke: to the last ink mark (same writing) or as a new mark. `last` = id and time of the last stroke. */
export function addStroke(marks: Mark[], page: number, color: string, pts: number[][], now: number, last: { id: string; at: number } | null, newId: () => string): { marks: Mark[]; id: string } {
  const prev = last && now - last.at <= JOIN_MS ? marks.find((m) => m.id === last.id) : undefined;
  if (prev && prev.kind === "ink" && prev.page === page && prev.color === color && !prev.read) {
    const [l, t, r, b] = markBox(prev);
    const near = pts.some(([x, y]) => x >= l - JOIN_PT && x <= r + JOIN_PT && y >= t - JOIN_PT && y <= b + JOIN_PT);
    if (near) return { marks: marks.map((m) => (m === prev ? { ...m, strokes: [...(m.strokes ?? []), pts] } : m)), id: prev.id };
  }
  const id = newId();
  return { marks: [...marks, { id, kind: "ink", page, color, width: 1.6, strokes: [pts] }], id };
}

/** The ink as a picture: black strokes on white, the writing scaled so its height is about `lineH` px. */
export function inkSvg(m: Mark, lineH = 96): { svg: string; w: number; h: number } {
  const [l, t, r, b] = markBox(m);
  const k = Math.min(6, Math.max(1, lineH / Math.max(1, b - t)));
  const pad = 16;
  const w = Math.min(2000, Math.round((r - l) * k + pad * 2)), h = Math.min(1200, Math.round((b - t) * k + pad * 2));
  const lines = (m.strokes ?? []).map((s) => `<polyline points="${s.map(([x, y]) => `${((x - l) * k + pad).toFixed(1)},${((y - t) * k + pad).toFixed(1)}`).join(" ")}"/>`).join("");
  const sw = Math.max(2, (m.width ?? 1.6) * k).toFixed(1);
  return { w, h, svg: `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}"><rect width="100%" height="100%" fill="#fff"/><g fill="none" stroke="#000" stroke-width="${sw}" stroke-linecap="round" stroke-linejoin="round">${lines}</g></svg>` };
}

/** The sentence a margin note in handwriting belongs to: the one on its line, else the nearest above or below. */
export function sentenceNear(p: PageLayout | undefined, box: number[]): Sentence | null {
  if (!p?.sentences.length) return null;
  const cy = (box[1] + box[3]) / 2, cx = (box[0] + box[2]) / 2;
  let best: Sentence | null = null, dist = Infinity;
  for (const s of p.sentences) for (const [l, t, r, b] of s.rects) {
    const dy = cy < t ? t - cy : cy > b ? cy - b : 0;
    const dx = cx < l ? l - cx : cx > r ? cx - r : 0;
    const d = dy * 4 + dx * 0.25; // a margin note is far to the side of its line: the line matters most
    if (d < dist) { dist = d; best = s; }
  }
  return best;
}

/** Ink marks still waiting to be read: not read, not tried, and with no note made from them yet. */
export function waitingInk(marks: Mark[], notes: Note[]): Mark[] {
  return marks.filter((m) => m.kind === "ink" && !m.read && !notes.some((n) => n.ink === m.id) && (m.strokes?.length ?? 0) > 0);
}

/** A reading that did not happen (the AI was answering a chat, or the engine is starting): try again after this many
 * ms, even if Ali writes nothing more. `tries` = how many times it already failed: 5 s, 10 s, 20 s… up to 2 minutes,
 * at most INK_TRIES times (then the next pen change starts again).
 * null = do not try again by itself: an answer ("not_writing" / "cant_read" are final), or no Photos model is set up
 * (trying again would only start loading the same missing model over and over). */
export const INK_TRIES = 6;
export function inkRetryMs(error: string, tries: number): number | null {
  const e = String(error);
  if (/not_writing|cant_read|no_model/.test(e) || tries >= INK_TRIES) return null;
  const base = /busy/.test(e) ? 5000 : 15000; // busy clears in seconds; an engine start or a failed call takes longer
  return Math.min(120_000, base * 2 ** Math.max(0, Math.min(10, tries)));
}

/** Erasing an ink mark also takes away the typed note read from it (it was only ever a copy of the ink). */
export function dropInk(notes: Note[], marks: Mark[], id: string): { notes: Note[]; marks: Mark[] } {
  return { notes: notes.filter((n) => n.ink !== id), marks: marks.filter((m) => m.id !== id) };
}
