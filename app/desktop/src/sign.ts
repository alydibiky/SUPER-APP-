// ✍ Sign documents (Ali's OK'd combined page SD1–SD6, 2026-12-09): the screen's exact parts, kept apart so they
// are tested. The checks themselves (same / changed / which document) are made by signing.py on the laptop.

/** One kept signature (SD1): drawn, from a photo of paper, or typed in a handwriting font. */
export interface KeptSign { id: string; how: "draw" | "photo" | "type"; img: string; used: number }

export const SIGNS_KEY = "sa_pdf_signs";
const OLD_KEY = "sa_pdf_sign";
export const MAX_SIGNS = 6;

/** The kept list as it is read from the browser's storage (the one signature kept before SD1 comes in first). */
export function readSigns(get: (k: string) => string | null): KeptSign[] {
  let list: KeptSign[] = [];
  try {
    const raw = JSON.parse(get(SIGNS_KEY) ?? "[]");
    if (Array.isArray(raw)) list = raw.filter((x) => x && typeof x.img === "string" && isPicture(x.img) && ["draw", "photo", "type"].includes(x.how))
      .map((x) => ({ id: String(x.id), how: x.how, img: x.img, used: Number(x.used) || 0 }));
  } catch { /* a damaged list: start again, never crash the screen */ }
  const old = get(OLD_KEY);
  if (old && isPicture(old) && !list.some((x) => x.img === old)) list.push({ id: "s-old", how: "draw", img: old, used: 0 });
  return order(list);
}

/** Last used first (SD1); a picture already kept is not kept twice; at most MAX_SIGNS (the oldest used goes). */
export function order(list: KeptSign[]): KeptSign[] { return [...list].sort((a, b) => b.used - a.used).slice(0, MAX_SIGNS); }
export function keep(list: KeptSign[], s: KeptSign): KeptSign[] { return order([s, ...list.filter((x) => x.img !== s.img)]); }
export function used(list: KeptSign[], id: string, now: number): KeptSign[] { return order(list.map((x) => (x.id === id ? { ...x, used: now } : x))); }
export function drop(list: KeptSign[], id: string): KeptSign[] { return list.filter((x) => x.id !== id); }
export const isPicture = (s: string) => /^data:image\/(png|jpeg);base64,[A-Za-z0-9+/=]+$/.test(s) && s.length <= 2_000_000;

/** SD1 photo: the paper goes, the ink stays. `px` is RGBA (as a canvas gives it). The paper's brightness is taken from
 *  the picture's edges (a signature is in the middle); a pixel well darker than the paper is ink, kept dark blue-black
 *  with its own darkness as its strength; everything else becomes see-through. A see-through pixel counts as white
 *  paper (the phone's drawing, PNG with no background). Returns the ink's box [x0,y0,x1,y1]
 *  (exclusive ends) or null when there is no ink. */
export function inkOnly(px: Uint8ClampedArray, w: number, h: number): number[] | null {
  // a see-through pixel is white paper (a drawing sent from the phone has no paper behind it); a half see-through
  // pixel is its colour laid on white
  const lum = (i: number) => { const a = px[i + 3] / 255; return (0.299 * px[i] + 0.587 * px[i + 1] + 0.114 * px[i + 2]) * a + 255 * (1 - a); };
  const edge: number[] = [];
  const step = Math.max(1, Math.floor((w + h) / 400));
  for (let x = 0; x < w; x += step) { edge.push(lum(x * 4), lum(((h - 1) * w + x) * 4)); }
  for (let y = 0; y < h; y += step) { edge.push(lum(y * w * 4), lum((y * w + w - 1) * 4)); }
  edge.sort((a, b) => a - b);
  const paper = edge[Math.floor(edge.length / 2)] ?? 255;
  const cut = paper * 0.72; // shadows and paper grain stay above this; pen ink is well below
  let x0 = w, y0 = h, x1 = 0, y1 = 0;
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
    const i = (y * w + x) * 4;
    const l = lum(i);
    if (l < cut) {
      const a = Math.min(255, Math.round(255 * Math.min(1, (cut - l) / (cut * 0.5))));
      px[i] = 22; px[i + 1] = 38; px[i + 2] = 110; px[i + 3] = a;
      if (x < x0) x0 = x; if (y < y0) y0 = y; if (x + 1 > x1) x1 = x + 1; if (y + 1 > y1) y1 = y + 1;
    } else {
      px[i + 3] = 0;
    }
  }
  return x1 > x0 ? [x0, y0, x1, y1] : null;
}

/** A signature put on the page (SD2): the picture's own shape inside the spot (never stretched), centred. */
export function fitIn(spot: number[], picW: number, picH: number): number[] {
  const [l, t, r, b] = spot;
  const k = Math.min((r - l) / Math.max(1, picW), (b - t) / Math.max(1, picH));
  const w = picW * k, h = picH * k, cx = (l + r) / 2, cy = (t + b) / 2;
  return [cx - w / 2, cy - h / 2, cx + w / 2, cy + h / 2].map((v) => Math.round(v * 100) / 100);
}

export const MIN_W = 24;
/** Drag a signature (SD2): moved by (dx, dy) points, kept whole on the page. */
export function moveRect(r: number[], dx: number, dy: number, pw: number, ph: number): number[] {
  const w = r[2] - r[0], h = r[3] - r[1];
  const x = Math.max(0, Math.min(pw - w, r[0] + dx)), y = Math.max(0, Math.min(ph - h, r[1] + dy));
  return [x, y, x + w, y + h].map((v) => Math.round(v * 100) / 100);
}
/** Resize by its bottom-right corner (SD2): the same shape (a signature is never squashed), at least MIN_W wide, and
 *  never past the page's edge. */
export function sizeRect(r: number[], dx: number, pw: number, ph: number): number[] {
  const w = r[2] - r[0], h = r[3] - r[1];
  const ratio = h / Math.max(1e-6, w);
  let nw = Math.max(MIN_W, w + dx);
  nw = Math.min(nw, pw - r[0], (ph - r[1]) / Math.max(1e-6, ratio));
  nw = Math.max(Math.min(MIN_W, w), nw);
  return [r[0], r[1], r[0] + nw, r[1] + nw * ratio].map((v) => Math.round(v * 100) / 100);
}
/** Is the point on the resize corner of this rect (a 10-point square, scaled for the zoom)? */
export const onCorner = (r: number[], x: number, y: number, tol = 10) => Math.abs(x - r[2]) <= tol && Math.abs(y - r[3]) <= tol;
export const inside = (r: number[], x: number, y: number) => x >= r[0] && x <= r[2] && y >= r[1] && y <= r[3];

/** What signing.py answers about a PDF (SD4 / SD5). */
export interface SignedState {
  state: "same" | "resaved" | "metadata_only" | "changed" | "before_signing" | "trail_broken" | "not_signed" | "unreadable";
  pages_changed?: number[]; pages_added?: number; pages_removed?: number; line?: number;
  record?: { rid: string; name: string; at: string; who: string; pages: number[]; id?: string };
  name?: string;
}
export type Tone = "ok" | "bad" | "plain";

/** The line at the top of an opened PDF (SD4) and each row of Check PDFs (SD5): the words and their colour.
 *  A re-save, or only the title/author changed, is NOT "changed" (the pages are the same). */
export function verdict(s: SignedState): { tone: Tone; key: string; vars: Record<string, string | number> } {
  const when = (s.record?.at ?? "").slice(0, 10).split("-").reverse().join("-");
  switch (s.state) {
    case "same": case "resaved": case "metadata_only":
      return { tone: "ok", key: "sg.same", vars: { when } };
    case "changed": {
      const parts: string[] = [];
      if (s.pages_changed?.length) parts.push(s.pages_changed.join(", "));
      const vars = { pages: parts.join(""), added: s.pages_added ?? 0, removed: s.pages_removed ?? 0, when };
      const key = s.pages_changed?.length
        ? (s.pages_changed.length === 1 ? "sg.changed_page" : "sg.changed_pages")
        : s.pages_added ? "sg.changed_added" : "sg.changed_removed";
      return { tone: "bad", key, vars };
    }
    case "before_signing": return { tone: "plain", key: "sg.before", vars: { when } };
    case "trail_broken": return { tone: "bad", key: "sg.trail_broken", vars: { n: s.line ?? 0 } };
    case "unreadable": return { tone: "bad", key: "sg.unreadable", vars: {} };
    default: return { tone: "plain", key: "sg.not_signed", vars: {} };
  }
}

/** The box of everything drawn (alpha > 0) on a see-through canvas, or null when nothing is drawn. */
export function alphaBox(px: Uint8ClampedArray, w: number, h: number): number[] | null {
  let x0 = w, y0 = h, x1 = 0, y1 = 0;
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
    if (px[(y * w + x) * 4 + 3] > 8) { if (x < x0) x0 = x; if (y < y0) y0 = y; if (x + 1 > x1) x1 = x + 1; if (y + 1 > y1) y1 = y + 1; }
  }
  return x1 > x0 ? [x0, y0, x1, y1] : null;
}

/** The handwriting fonts for a typed signature (SD1), the first one Windows has. */
export const HAND_FONTS = '"Segoe Script", "Lucida Handwriting", "Brush Script MT", "Ink Free", cursive';
