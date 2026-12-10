// 📄 PDF (Ali's picks R5 W5 N5 E4 C3 C4, combined page OK'd 2026-12-07): talks to the Rust desk
// (src-tauri/src/pdf_app.rs), which runs app/sidecar/pdf/pdf_app.py. The screen never holds a path: Ali picks files
// with Windows' own picker and each one gets a short id. Outside the app (browser previews, screenshots) a clearly
// labelled example plays instead: "Operating manual.pdf" and "KOC permit.pdf", drawn here, nothing read or written.
import { invoke } from "@tauri-apps/api/core";
import { inTauri } from "./engine";
import { layOut } from "../../sidecar/pdf/notes_layout.js";

export interface PageInfo { w: number; h: number; turn: number }
export interface Sentence { start: number; end: number; text: string; rects: number[][] }
export interface PageLayout { w: number; h: number; text: string; rtl: boolean; sentences: Sentence[] }
export interface Anchor { page: number; start: number; end: number; quote: string; prefix: string; suffix: string; page_sha: string }
export interface Where { page: number; start: number; end: number; how: "same" | "moved" | "fuzzy" | "lost" | string }
export interface Note { id: string; text: string; label: string; anchor: Anchor; where?: Where; ink?: string }
export type MarkKind = "highlight" | "ink" | "text" | "sign" | "stamp" | "cover" | "rect";
export interface Mark {
  id: string; kind: MarkKind; page: number; color: string;
  rect?: number[]; rects?: number[][]; strokes?: number[][][]; width?: number; text?: string; size?: number; img?: string;
  /** ink only: tried by the Photos model ("note" = a Handwritten note was made from it; "typed" = Ali typed its
   * card himself after "Couldn't read · Type it", HS-U2). */
  read?: "note" | "not_writing" | "cant_read" | "typed";
}
export interface Field { name: string; type: "text" | "choice" | "box"; value: string; page: number; rect: number[] }
export interface Toc { title: string; page: number; level: number }
export interface FileView { id: string; name: string; size: number }
export interface Opened {
  ok: boolean; sha: string; name: string; pages: PageInfo[]; toc: Toc[]; fields: Field[]; layout: (PageLayout | null)[];
  notes: Note[]; marks: Mark[]; saved: string;
  /** SD4: how this PDF compares with a document signed in this app (null: not one) */
  signed?: import("./sign").SignedState | null;
}
export interface Rendered { img: string; px: number[]; scale: number }
export interface Hit { page: number; text: string; rects: number[][] }
export interface Made { id?: string; path?: string; name?: string; pages?: number }
export interface Answer { ok: boolean; refused?: string; detail?: string; [k: string]: unknown }

// ---------- pure helpers (tested in tests/pdf.test.ts) ----------

/** Edge's zoom steps (per cent). */
export const ZOOMS = [25, 33, 50, 67, 75, 80, 90, 100, 110, 125, 150, 175, 200, 250, 300, 400];
export function zoomStep(z: number, dir: 1 | -1): number {
  if (dir > 0) return ZOOMS.find((s) => s > z + 0.5) ?? ZOOMS[ZOOMS.length - 1];
  return [...ZOOMS].reverse().find((s) => s < z - 0.5) ?? ZOOMS[0];
}

/** The letters of a page's text as Python counts them (code points, not UTF-16 halves). */
const letters = (s: string) => Array.from(s);

/** How a note remembers its sentence: the same fields as pdf_notes.make_anchor (32 letters around it, the page's
 *  SHA-256 cut to 16). Checked against Python's own output in the test. */
export async function makeAnchor(pages: (PageLayout | null)[], page: number, start: number, end: number): Promise<Anchor> {
  const text = pages[page]?.text ?? "";
  const t = letters(text);
  const bytes = new TextEncoder().encode(text);
  const hash = await crypto.subtle.digest("SHA-256", bytes);
  const hex = Array.from(new Uint8Array(hash)).map((b) => b.toString(16).padStart(2, "0")).join("").slice(0, 16);
  return {
    page, start, end, quote: t.slice(start, end).join(""),
    prefix: t.slice(Math.max(0, start - 32), start).join(""), suffix: t.slice(end, end + 32).join(""), page_sha: hex,
  };
}

/** Task 12: a large PDF opens with only its first pages (and its notes' pages) read; these say which pages to read
 *  next: those around the pages on screen first, then the rest (after the view, then before it), `chunk` at a time.
 *  Pages that could not be read (`skip`) are not asked again. */
export function layoutToRead(layout: (PageLayout | null)[], near: number[], skip: Set<number> = new Set(), chunk = 40): number[] {
  const miss = (p: number) => p >= 0 && p < layout.length && !layout[p] && !skip.has(p);
  const close = [...new Set(near.flatMap((p) => [p - 1, p, p + 1, p + 2, p + 3]))].filter(miss).sort((a, b) => a - b);
  if (close.length) return close;
  const from = Math.max(0, Math.min(layout.length, ...near));
  return [...Array(layout.length).keys()].map((i) => (from + i) % layout.length).filter(miss).slice(0, chunk);
}
/** The pages read later put in their places (a page already there is never replaced). */
export function mergeLayout(layout: (PageLayout | null)[], got: Record<number, PageLayout>): (PageLayout | null)[] {
  return layout.map((L, i) => L ?? got[i] ?? null);
}

/** The sentence under a point (points, top-left of the page as seen); else the nearest one on that line. */
export function sentenceAt(p: PageLayout | undefined, x: number, y: number): Sentence | null {
  if (!p) return null;
  let best: Sentence | null = null, dist = Infinity;
  for (const s of p.sentences) {
    for (const [l, t, r, b] of s.rects) {
      const dx = x < l ? l - x : x > r ? x - r : 0;
      const dy = y < t ? t - y : y > b ? y - b : 0;
      const d = dy * 4 + dx; // the right line first, then the nearest on it
      if (d < dist) { dist = d; best = s; }
    }
  }
  return dist <= 40 ? best : null;
}

/** The top of a sentence (where its note's card wants to sit). */
export const sentenceTop = (s: Sentence) => Math.min(...s.rects.map((r) => r[1]));

/** The note cards of one page in the margin, each beside its sentence, never overlapping (notes_layout.js). */
export function lane(p: PageLayout, notes: Note[], heights: Record<string, number>, gap = 8) {
  const cards = notes.flatMap((n) => {
    const w = n.where;
    if (!w || w.how === "lost") return [];
    const s = p.sentences.find((x) => x.start === w.start && x.end === w.end) ?? p.sentences.find((x) => x.start <= w.start && w.start < x.end);
    return s ? [{ id: n.id, want: sentenceTop(s), height: heights[n.id] ?? 60 }] : [];
  });
  return layOut(cards, p.h, gap);
}

/** [left, top, right, bottom] from two corners. */
/** One rule for typed words (screen and saved copy, pdf_app.py's layer uses the same size and box): a letter is at
 * most 0.6 of the size wide, a line 1.35 of the size high. Lines are never wrapped, on screen or in the copy. */
const CHAR_W = 0.6;
const longest = (text: string) => Math.max(1, ...text.split("\n").map((l) => [...l].length));
/** The box for typed text placed at (x, y): wide and tall enough for every typed line. */
export function textRect(text: string, x: number, y: number, size = 11): number[] {
  return [x, y, x + longest(text) * size * CHAR_W + 6, y + text.split("\n").length * size * 1.35 + 4];
}
/** Cover (retype printed text): the words fit inside the white box, in height and in width. */
export function coverSize(text: string, r: number[]): number {
  return Math.max(4, Math.min(14, (r[3] - r[1]) * 0.7, (r[2] - r[0] - 2) / (longest(text) * CHAR_W)));
}

export function box(a: number[], b: number[]): number[] {
  return [Math.min(a[0], b[0]), Math.min(a[1], b[1]), Math.max(a[0], b[0]), Math.max(a[1], b[1])];
}

/** The outer box of a mark (for Erase and selection). */
export function markBox(m: Mark): number[] {
  if (m.kind === "highlight" && m.rects?.length) return m.rects.reduce((a, r) => [Math.min(a[0], r[0]), Math.min(a[1], r[1]), Math.max(a[2], r[2]), Math.max(a[3], r[3])]);
  if (m.kind === "ink" && m.strokes?.length) {
    const pts = m.strokes.flat();
    const w = m.width ?? 1.5;
    return [Math.min(...pts.map((p) => p[0])) - w, Math.min(...pts.map((p) => p[1])) - w, Math.max(...pts.map((p) => p[0])) + w, Math.max(...pts.map((p) => p[1])) + w];
  }
  return m.rect ?? [0, 0, 0, 0];
}

/** The top-most mark at a point on a page (the last one drawn), for Erase. */
export function markAt(marks: Mark[], page: number, x: number, y: number, pad = 3): Mark | null {
  for (let i = marks.length - 1; i >= 0; i--) {
    const m = marks[i];
    if (m.page !== page) continue;
    const [l, t, r, b] = markBox(m);
    if (x >= l - pad && x <= r + pad && y >= t - pad && y <= b + pad) return m;
  }
  return null;
}

/** Highlight the sentences a drag went over (their own line boxes), or the dragged box if no text is there. */
export function highlightRects(p: PageLayout | undefined, sel: number[]): number[][] {
  const [l, t, r, b] = sel;
  const hit = (p?.sentences ?? []).flatMap((s) => s.rects).filter((q) => q[0] < r && q[2] > l && q[1] < b && q[3] > t)
    .map((q) => [Math.max(q[0], l), q[1], Math.min(q[2], r), q[3]]);
  return hit.length ? hit : [sel];
}

/** "Restored: 3 notes, 1 highlight, 1 signature" — what came back when a PDF was opened again. */
export function restoredParts(notes: Note[], marks: Mark[]): [string, number][] {
  const n = (k: MarkKind) => marks.filter((m) => m.kind === k).length;
  const parts: [string, number][] = [["notes", notes.length], ["highlights", n("highlight")], ["drawings", n("ink")],
    ["texts", n("text")], ["signatures", n("sign")], ["stamps", n("stamp")], ["covers", n("cover") + n("rect")]];
  return parts.filter(([, k]) => k > 0);
}

/** Organise: the pages after moving page `from` to place `to` (0-based), as a "keep" list for own_files. */
export function movePage(order: number[], from: number, to: number): number[] {
  const out = order.filter((_, i) => i !== from);
  out.splice(Math.max(0, Math.min(out.length, to)), 0, order[from]);
  return out;
}

/** Split: "1-3, 4, 6-9" → one part per piece, as own_files reads them ([[[1, 3]], [4], [[6, 9]]]); null if unclear. */
export function parseParts(s: string, n: number): (number | number[])[][] | null {
  const out: (number | number[])[][] = [];
  for (const raw of s.split(/[,،;]/).map((x) => x.trim()).filter(Boolean)) {
    const m = /^(\d+)\s*[-–]\s*(\d+)$/.exec(raw) ?? /^(\d+)$/.exec(raw);
    if (!m) return null;
    const a = Number(m[1]), b = Number(m[2] ?? m[1]);
    if (a < 1 || b > n || a > b) return null;
    out.push(a === b ? [a] : [[a, b]]);
  }
  return out.length ? out : null;
}

/** Organise: the turns to give, by the page's ORIGINAL number (1-based), only 90 / 180 / 270. */
export function turnsByPage(turns: Record<number, number>): Record<string, number> {
  return Object.fromEntries(Object.entries(turns).map(([p, x]) => [String(Number(p) + 1), ((x % 360) + 360) % 360] as [string, number]).filter(([, x]) => x));
}

/** A short id for a new note or mark (kept with the PDF). */
export const newId = (k: string) => `${k}${Date.now().toString(36)}${Math.floor(Math.random() * 1296).toString(36)}`;

// ---------- the calls ----------

export async function pdfPick(many: boolean, pictures = false): Promise<FileView[]> {
  if (inTauri()) return invoke<FileView[]>("pdf_pick", { many, pictures });
  if (pictures) return [{ id: "p1", name: "site photo 1.jpg", size: 1_200_000 }, { id: "p2", name: "site photo 2.jpg", size: 980_000 }];
  const all = [{ id: "m", name: "Operating manual.pdf", size: 4_200_000 }, { id: "k", name: "KOC permit.pdf", size: 96_000 }, { id: "q", name: "Q-2026-114.pdf", size: 84_000 }];
  return [all[previewPicks++ % all.length]];
}

export async function pdfCall<T = Answer>(op: string, ids: string[], args: Record<string, unknown> = {}): Promise<T> {
  if (inTauri()) return invoke<T>("pdf_call", { op, ids, args });
  return preview(op, ids, args) as T;
}

/** U7: a picture of Ali's ink (PNG, base64) → the typed words, read on this laptop by the Photos model.
 * Errors: "busy", "not_ready", "no_model" (try later), "not_writing", "cant_read" (it stays a drawing).
 * The preview (outside the app) plays a labelled example reading. */
export async function pdfReadInk(png: string): Promise<string> {
  if (inTauri()) return invoke<string>("pdf_read_ink", { png });
  // preview only (screenshots of HS2): localStorage "sa_ink_preview" plays another answer: slow | no_model | cant_read | not_writing
  let play = "";
  try { play = localStorage.getItem("sa_ink_preview") ?? ""; } catch { /* no storage: the usual example */ }
  await new Promise((r) => setTimeout(r, play === "slow" ? 60_000 : 400));
  if (["no_model", "cant_read", "not_writing"].includes(play)) throw new Error(play);
  return "Check the wind on site before the 7 am lift";
}

export interface NotesAdded { book: number; title: string; notes: number; pages: number; replaced: boolean }
/** Save → "Also add my notes to a library…" (asked first): the open PDF's kept notes go into library `lib`. */
export async function pdfNotesToLibrary(id: string, lib: string, preview_notes = 0, name = ""): Promise<NotesAdded> {
  if (inTauri()) return invoke<NotesAdded>("pdf_notes_to_library", { id, lib });
  return { book: 99, title: `${name.replace(/\.pdf$/i, "")} (my notes)`, notes: preview_notes, pages: 1, replaced: false };
}

export async function pdfOpenMade(id: string, folder: boolean): Promise<void> {
  if (inTauri()) return invoke("pdf_open_made", { id, folder });
}

// ---------- the labelled stand-in (previews and screenshots only) ----------

interface Doc { name: string; pages: { w: number; h: number; lines: [string, number, boolean?][] }[]; fields: Field[] }
const MANUAL: [string, number, boolean?][] = [
  ["7.3 Load chart, main boom", 15, true],
  ["Before every lift, check the counterweight shown on the display matches the chart in use.", 11],
  ["With 21 t counterweight and outriggers fully out, the crane lifts 18.6 t at 12 m radius with the 36.4 m boom.", 11],
  ["Never set up on soft ground without load-spreading pads under every outrigger float.", 11],
  ["Wind above 9.8 m/s (35 km/h): stop lifting and lower the load.", 11],
  ["Values include the hook block (450 kg); subtract slings and shackles from the table value.", 11],
];
const DOCS: Record<string, Doc> = {
  m: { name: "Operating manual.pdf", pages: [{ w: 595, h: 842, lines: MANUAL }, { w: 595, h: 842, lines: [["7.4 Outriggers", 15, true], ["Set all four outriggers fully out before lifting.", 11]] }], fields: [] },
  k: {
    name: "KOC permit.pdf",
    pages: [{ w: 595, h: 842, lines: [["Work Permit: Lifting operation", 15, true], ["Permit no.", 11], ["Location", 11], ["Equipment", 11], ["Valid", 11], ["Contractor sign", 11]] }],
    fields: ["no", "loc", "eq", "valid"].map((name, i) => ({ name, type: "text" as const, value: i === 0 ? "LP-55871" : "", page: 0, rect: [190, 101.5 + i * 27.95, 520, 119.5 + i * 27.95] })),
  },
  q: { name: "Q-2026-114.pdf", pages: [{ w: 595, h: 842, lines: [["Crane Rental Quotation Q-2026-114", 15, true], ["100 t mobile crane, with fuel · 6 days × 950 = 5,700", 11], ["Operator + rigger · 6 days × 120 = 720", 11], ["Mobilisation + demobilisation · 1 trip × 400 = 400", 11], ["Total 6,820 KWD", 11, true]] }, { w: 595, h: 842, lines: [["Terms", 15, true], ["Payment within 30 days.", 11]] }], fields: [] },
};
const WRAP = 88;
function layoutOf(d: Doc): PageLayout[] {
  return d.pages.map((p) => {
    let y = 72, text = "";
    const sentences: Sentence[] = [];
    for (const [line, size] of p.lines) {
      const parts = line.length > WRAP ? [line.slice(0, line.lastIndexOf(" ", WRAP)), line.slice(line.lastIndexOf(" ", WRAP) + 1)] : [line];
      const rects = parts.map((s, i) => [72, y + i * size * 1.45, 72 + s.length * size * 0.45, y + i * size * 1.45 + size]);
      if (text) text += " ";
      sentences.push({ start: letters(text).length, end: letters(text).length + letters(line).length, text: line, rects });
      text += line;
      y += parts.length * size * 1.45 + 12;
    }
    return { w: p.w, h: p.h, text, rtl: false, sentences };
  });
}
function svgPage(d: Doc, pi: number, scale: number): string {
  const p = d.pages[pi], L = layoutOf(d)[pi];
  const esc = (s: string) => s.replace(/&/g, "&amp;").replace(/</g, "&lt;");
  const rows = L.sentences.flatMap((s, i) => {
    const [, size, bold] = p.lines[i];
    const parts = s.rects.length > 1 ? [s.text.slice(0, s.text.lastIndexOf(" ", WRAP)), s.text.slice(s.text.lastIndexOf(" ", WRAP) + 1)] : [s.text];
    return parts.map((t, k) => `<text x="72" y="${s.rects[k][3] - 2}" font-size="${size}" ${bold ? 'font-weight="700"' : ""}>${esc(t)}</text>`);
  });
  const boxes = d.fields.filter((f) => f.page === pi).map((f) => `<rect x="${f.rect[0]}" y="${f.rect[1]}" width="${f.rect[2] - f.rect[0]}" height="${f.rect[3] - f.rect[1]}" fill="#eef4ff" stroke="#8aa"/>`);
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${p.w * scale}" height="${p.h * scale}" viewBox="0 0 ${p.w} ${p.h}"><rect width="100%" height="100%" fill="#fff"/><g font-family="Georgia, serif" fill="#222">${rows.join("")}</g>${boxes.join("")}<text x="${p.w / 2}" y="${p.h - 30}" font-size="9" text-anchor="middle" fill="#888">Example page (preview) · p. ${pi + 1} / ${d.pages.length}</text></svg>`;
  return "data:image/svg+xml;base64," + btoa(unescape(encodeURIComponent(svg)));
}
let previewPicks = 0;
const kept: Record<string, { notes: Note[]; marks: Mark[] }> = {};
function seed(): void {
  if (kept.m) return;
  const L = layoutOf(DOCS.m)[0];
  const at = (i: number, id: string, text: string, label: string): Note => {
    const s = L.sentences[i];
    return { id, text, label, anchor: { page: 0, start: s.start, end: s.end, quote: s.text, prefix: "", suffix: "", page_sha: "" }, where: { page: 0, start: s.start, end: s.end, how: "same" } };
  };
  kept.m = {
    notes: [at(2, "n1", "At GC-15 we lift 14 t at 12 m: 75 % of the 18.6 t allowed.", "Typed · 07-12-2026"),
      at(3, "n2", "الأرض طرية عند الركن الشمالي، ألواح 1.2 متر", "Typed · 07-12-2026"),
      at(4, "n3", "Check the wind on site before the 7 am lift", "Typed · 07-12-2026")],
    marks: [{ id: "h1", kind: "highlight", page: 0, color: "#facc15", rects: L.sentences[2].rects.map((r) => [...r]) }],
  };
}
const PV_REC = { rid: "r1", name: "KOC permit (signed).pdf", at: "2026-12-08T10:41:05", who: "Ali", pages: [1], id: "k" };
function preview(op: string, ids: string[], args: Record<string, unknown>): Answer {
  seed();
  const key = ids[0] === "k" ? "k" : ids[0] === "q" ? "q" : "m";
  const d = DOCS[key];
  const made = (name: string): Answer => ({ ok: true, id: "made", path: "Documents\\Super App\\PDF\\" + name, name });
  const stem = d.name.replace(/\.pdf$/, "");
  switch (op) {
    case "open": {
      const k = kept[key] ?? { notes: [], marks: [] };
      return { ok: true, sha: key.repeat(64), name: d.name, pages: d.pages.map((p) => ({ w: p.w, h: p.h, turn: 0 })), toc: key === "m" ? [{ title: "7.3 Load chart, main boom", page: 0, level: 0 }, { title: "7.4 Outriggers", page: 1, level: 0 }] : [],
        // like a large PDF (Task 12): only the first page and the notes' pages are read at open; the screen asks for the rest
        fields: d.fields, layout: layoutOf(d).map((L, i) => (i === 0 || k.notes.some((n) => n.anchor.page === i) ? L : null)), notes: k.notes, marks: k.marks, saved: key === "m" ? "2026-12-07T18:12:00" : "",
        // SD4 example: the permit was signed here on 08-12-2026; the quote is the copy changed on page 1 after signing
        signed: key === "k" ? { state: "same", record: PV_REC } : key === "q" ? { state: "changed", pages_changed: [1], pages_added: 0, pages_removed: 0, record: { ...PV_REC, rid: "r2", name: "Q-2026-114 (signed).pdf", id: "made" } } : null };
    }
    case "sign_spot": { const p = d.pages.length - 1, pg = d.pages[p]; return { ok: true, spot: { page: p, rect: [pg.w - 230, pg.h - 170, pg.w - 80, pg.h - 126], label: "signature" } }; }
    case "sign_check": return { ok: true, files: ids.map((id) => ({ name: DOCS[id === "k" ? "k" : id === "q" ? "q" : "m"].name,
      ...(id === "k" ? { state: "same", record: PV_REC } : id === "q" ? { state: "changed", pages_changed: [1], pages_added: 0, pages_removed: 0, record: { ...PV_REC, name: "Q-2026-114 (signed).pdf" } } : { state: "not_signed" }) })) };
    case "sign_record": return { ok: true, record: key === "m" ? null : { ...PV_REC, pages_total: d.pages.length, lines: [
      { n: 1, at: "2026-12-08T10:40:12", what: "created", who: "Ali", pages: [] }, { n: 2, at: "2026-12-08T10:41:05", what: "signed", who: "Ali", pages: [1] },
      { n: 3, at: "2026-12-09T09:12:40", what: "verified", who: "Ali", pages: [] }] } };
    case "layout_pages": { const all = layoutOf(d); return { ok: true, pages: Object.fromEntries((args.pages as number[]).filter((p) => p < all.length).map((p) => [String(p), all[p]])) }; }
    case "render": { const s = Number(args.scale ?? 1.5); const p = d.pages[Number(args.page ?? 0)]; return { ok: true, img: svgPage(d, Number(args.page ?? 0), s), px: [p.w * s, p.h * s], scale: s }; }
    case "thumbs": return { ok: true, thumbs: d.pages.map((_, i) => svgPage(d, i, 0.2)), pages: d.pages.length };
    case "search": {
      const q = String(args.q ?? "").toLowerCase();
      const hits: Hit[] = q ? layoutOf(d).flatMap((p, pi) => p.sentences.filter((s) => s.text.toLowerCase().includes(q)).map((s) => ({ page: pi, text: s.text, rects: s.rects }))) : [];
      return { ok: true, hits };
    }
    case "keep": { const data = args.data as { notes: Note[]; marks: Mark[] }; kept[key] = data; return { ok: true, notes: data.notes.length, marks: data.marks.length }; }
    case "save": {
      const signs = (kept[key]?.marks ?? []).filter((m) => m.kind === "sign").map((m) => m.page + 1);
      return signs.length ? { ...made(stem + " (signed).pdf"), steps: ["marks", ...(args.record_page ? ["record_page"] : []), "signed"], signed: { rid: "r9", pages: [...new Set(signs)] } }
        : { ...made(stem + " (edited).pdf"), steps: ["notes", "marks"] };
    }
    case "to_word": return { ...made(stem + " (Word).docx"), same: true, rounds: 2, pages_src: d.pages.length, pages_out: d.pages.length,
      pages: d.pages.map((_, i) => ({ page: i + 1, lines: 6, found: 6, ok: true, max_dy: i ? 0.4 : 0.8, max_width: 99.4 })) };
    case "to_excel": return { ...made(stem + " (Excel).xlsx"), tables: 1, formulas: 4, check: { ok: true, cells: 12, wrong: [] } };
    case "compress": return made(stem + " (smaller).pdf");
    case "numbers": return made(stem + " (numbered).pdf");
    case "password": return String(args.password ?? "").length < 4 ? { ok: false, refused: "password_length" } : made(stem + " (locked).pdf");
    case "images": return made("site photo 1 (pictures).pdf");
    case "merge": case "split": case "pages": return { ok: true, made: [{ id: "made", path: "Documents\\Super App\\PDF\\" + stem + ` (${op}).pdf`, name: stem + ` (${op}).pdf`, pages: d.pages.length }] };
    default: return { ok: false, refused: "op" };
  }
}

/** SH2: a PDF to open when the PDF screen shows next ("Open in PDF" from Settings → Phone link). */
let waitingOpen: FileView[] = [];
export function queuePdfOpen(f: FileView) { waitingOpen.push(f); }
export function takePdfOpen(): FileView[] { const w = waitingOpen; waitingOpen = []; return w; }
