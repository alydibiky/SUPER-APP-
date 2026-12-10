// HS2 + HS5 (Ali's picks, page lines HS-U1..U6): the ONE place that decides what each ink shows while the Photos
// model reads it. The screen only draws what this says; tested in tests/inkState.test.ts (examples + generator).
//   HS-U1 being read → a small grey "Reading…" tag under the ink; it goes when the Handwritten card appears.
//   HS-U2 couldn't read → "Couldn't read · Type it · Try again" (Type it = an empty card beside the same sentence).
//   HS-U3 no Photos model → "Waiting for the Photos model · Turn it on"; read by itself once the model is on.
//   HS-U4 a drawing (arrow, circle, underline) → no tag and no card.
//   HS-U5 "Turn into text" (right-click / long-press) on any ink with no card: read on purpose.
//   HS-U6 the ink itself is never changed or removed here (only Erase removes it); nothing leaves the laptop.
import type { Mark, Note } from "./pdf";
import { markBox } from "./pdf";
import { DRAW_COLORS, inkRetryMs, waitingInk } from "./ink";

/** What the screen knows now about one ink (not saved with the PDF):
 *  queued = will be read next (Ali asked, or a reading that did not happen is tried again), reading = with the model,
 *  model_off = no Photos model, failed = tried INK_TRIES times and never got an answer.
 *  asked = Ali asked for it (Turn into text / Try again): it is writing, so "not writing" counts as "couldn't read".
 *  after = a retry waits until then (ms clock; the AI was busy or the engine starting). */
export interface Live { s: "queued" | "reading" | "model_off" | "failed"; asked: boolean; after?: number }
export type LiveMap = Record<string, Live>;
export type InkTag = "reading" | "cant_read" | "model_off" | null;
export interface InkView { tag: InkTag; card: boolean; canTurn: boolean }

/** HS-U1..U5: the tag under one ink, whether it has its card, and whether "Turn into text" is offered. */
export function inkView(m: Mark, notes: Note[], l?: Live): InkView {
  if (m.kind !== "ink") return { tag: null, card: false, canTurn: false };
  if (notes.some((n) => n.ink === m.id)) return { tag: null, card: true, canTurn: false }; // the card replaces the tag
  if (l?.s === "queued" || l?.s === "reading") return { tag: "reading", card: false, canTurn: false };
  if (l?.s === "model_off") return { tag: "model_off", card: false, canTurn: true };
  if (l?.s === "failed" || m.read === "cant_read") return { tag: "cant_read", card: false, canTurn: true };
  return { tag: null, card: false, canTurn: true }; // a drawing, a card Ali deleted, ink from before, or not read yet
}

/** The next ink to read (`now` = ms clock): one Ali asked for first, then new ink. Never one waiting for the model (it is read when
 *  the model comes on) or one whose tries ran out (it waits for Try again), so the model is not asked over and over. */
export function nextToRead(marks: Mark[], notes: Note[], live: LiveMap, now = Infinity): { m: Mark; asked: boolean } | null {
  const hasCard = (m: Mark) => notes.some((n) => n.ink === m.id);
  const ok = (m: Mark) => m.kind === "ink" && (m.strokes?.length ?? 0) > 0 && !hasCard(m);
  const due = (m: Mark) => (live[m.id]?.after ?? 0) <= now;
  const q = marks.find((m) => ok(m) && due(m) && live[m.id]?.s === "queued" && live[m.id].asked);
  if (q) return { m: q, asked: true };
  const w = waitingInk(marks, notes).find((m) => { const s = live[m.id]?.s; return s !== "model_off" && s !== "failed" && s !== "reading" && due(m); });
  if (w) return { m: w, asked: false };
  const r = marks.find((m) => ok(m) && due(m) && live[m.id]?.s === "queued"); // a retry of ink already tried before
  return r ? { m: r, asked: false } : null;
}

/** One reading's answer → what is saved on the ink (`read`), what the screen shows next (`live`, null = nothing),
 *  whether to make the card from the text, and when to try again by itself. `tries` = failed tries so far. */
export function inkOutcome(err: string | null, asked: boolean, tries: number, now = 0): { read?: Mark["read"]; live: Live | null; card: boolean; retryMs: number | null } {
  if (err === null) return { read: "note", live: null, card: true, retryMs: null };
  const e = String(err);
  if (/not_writing/.test(e)) return { read: asked ? "cant_read" : "not_writing", live: null, card: false, retryMs: null };
  if (/cant_read/.test(e)) return { read: "cant_read", live: null, card: false, retryMs: null };
  if (/no_model/.test(e)) return { live: { s: "model_off", asked }, card: false, retryMs: null };
  const ms = inkRetryMs(e, tries);
  return ms === null ? { live: { s: "failed", asked }, card: false, retryMs: null } : { live: { s: "queued", asked, after: now + ms }, card: false, retryMs: ms };
}

/** Turn into text / Try again: read this ink on purpose. Ignored while it is read or once it has its card. */
export function ask(live: LiveMap, m: Mark, notes: Note[]): LiveMap {
  return inkView(m, notes, live[m.id]).canTurn ? { ...live, [m.id]: { s: "queued", asked: true } } : live;
}

/** The Photos model came on: every ink waiting for it is read now (in order, one at a time). */
export function modelOn(live: LiveMap): LiveMap {
  let out = live;
  for (const [id, l] of Object.entries(live)) if (l.s === "model_off") out = { ...out, [id]: { ...l, s: "queued" } };
  return out;
}

export function setLive(live: LiveMap, id: string, l: Live | null): LiveMap {
  if (l) return { ...live, [id]: l };
  if (!(id in live)) return live;
  const { [id]: _gone, ...rest } = live;
  return rest;
}

/** The Photos model as the Models desk plans it: "" = none ready, else "<model>:<state>" (downloaded or loaded). */
export function photosKey(v: { plans: { job: string; model: string | null }[]; items: { id: string; state: string }[] }): string {
  const model = v.plans.find((p) => p.job === "Photos")?.model;
  const st = model ? v.items.find((i) => i.id === model)?.state : undefined;
  return model && (st === "loaded" || st === "installed") ? `${model}:${st}` : "";
}

/** Read again only when the Photos model CHANGED to a ready one since the reading said "no model" (`offKey`):
 *  a model that is there but would not load keeps the same key, so it is not loaded again every few seconds. */
export function modelCameOn(offKey: string, nowKey: string): boolean {
  return nowKey !== "" && nowKey !== offKey;
}

/** HS5 "Change colour": only that ink's colour changes, to one of the Draw tool's colours. Its strokes, what the model
 *  said (`read`) and its card's link stay exactly as they were, so it is not read again and keeps its card. */
export function recolour(marks: Mark[], id: string, color: string): Mark[] {
  if (!(DRAW_COLORS as readonly string[]).includes(color)) return marks;
  return marks.map((m) => (m.id === id && m.kind === "ink" && m.color !== color ? { ...m, color } : m));
}

/** The ink under a press (right-click / long-press): the top one, with a little room for a finger. */
export function inkAt(marks: Mark[], page: number, x: number, y: number, pad = 6): Mark | null {
  for (let i = marks.length - 1; i >= 0; i--) {
    const m = marks[i];
    if (m.kind !== "ink" || m.page !== page) continue;
    const [l, t, r, b] = markBox(m);
    if (x >= l - pad && x <= r + pad && y >= t - pad && y <= b + pad) return m;
  }
  return null;
}

/** Where the tag sits (points): just under the ink, lined up with its right edge in the right half of the page
 *  (margin notes on English pages) and its left edge in the left half (Arabic pages), so it stays on the page. */
export function tagPlace(m: Mark, pageW: number): { top: number; left?: number; right?: number } {
  const [l, , r, b] = markBox(m);
  const top = b + 3;
  return (l + r) / 2 > pageW / 2 ? { top, right: Math.max(2, pageW - r) } : { top, left: Math.max(2, l) };
}
