// Real-looking materials made by code (KR2: "very high quality with all materials"): wood grain for veneers,
// veins for marble, a fine speckle for melamine/MDF. No download: the same seed draws the same board every time.
// Each look also says how the surface takes light (roughness, clear coat) for the 3D view and the render.

/** Smooth random noise (value noise, 2D, tiling-free), from a seed. */
function noise2(seed: number) {
  const h = (x: number, y: number) => { let n = (x * 374761393 + y * 668265263 + seed * 2246822519) | 0; n = (n ^ (n >>> 13)) * 1274126177; return ((n ^ (n >>> 16)) >>> 0) / 4294967296; };
  const s = (t: number) => t * t * (3 - 2 * t);
  return (x: number, y: number) => {
    const xi = Math.floor(x), yi = Math.floor(y), xf = s(x - xi), yf = s(y - yi);
    const a = h(xi, yi), b = h(xi + 1, yi), c = h(xi, yi + 1), d = h(xi + 1, yi + 1);
    return a + (b - a) * xf + (c - a) * yf + (a - b - c + d) * xf * yf;
  };
}
function fbm(n: (x: number, y: number) => number, x: number, y: number, oct = 5) {
  let v = 0, amp = 0.5, f = 1;
  for (let i = 0; i < oct; i++) { v += amp * n(x * f, y * f); amp *= 0.5; f *= 2; }
  return v;
}
const hex = (c: string) => [1, 3, 5].map((i) => parseInt(c.slice(i, i + 2), 16));
const mix = (a: number[], b: number[], t: number) => a.map((v, i) => v + (b[i] - v) * t);

/** The floors the sample board and the render can show (not cut, so not in the materials library). */
export const FLOORS: { id: string; name: string }[] = [
  { id: "floorOak", name: "Oak planks" }, { id: "floorWalnut", name: "Walnut planks" }, { id: "floorStone", name: "Stone tiles" }, { id: "floorConcrete", name: "Polished concrete" },
];

export interface Look { planks?: number; kind: "wood" | "marble" | "flat"; light: string; dark: string; rough: number; coat: number; seed: number }

/** How each material in the library looks (the ids are the ones in units.ts). */
export const LOOKS: Record<string, Look> = {
  oak18: { kind: "wood", light: "#d6b48a", dark: "#9c7448", rough: 0.5, coat: 0.15, seed: 11 },
  walnut18: { kind: "wood", light: "#6e4a30", dark: "#33200f", rough: 0.45, coat: 0.25, seed: 23 },
  marble: { kind: "marble", light: "#f1efeb", dark: "#8e8a86", rough: 0.12, coat: 0.6, seed: 37 },
  whiteglossmdf: { kind: "flat", light: "#f7f7f5", dark: "#ecebe8", rough: 0.06, coat: 1, seed: 41 },
  blackmdf: { kind: "flat", light: "#2d2d2d", dark: "#222222", rough: 0.75, coat: 0, seed: 43 },
  sagemdf: { kind: "flat", light: "#7d927f", dark: "#6f8471", rough: 0.6, coat: 0.05, seed: 47 },
  white18: { kind: "flat", light: "#f3efe6", dark: "#e7e2d6", rough: 0.6, coat: 0, seed: 53 },
  grey18: { kind: "flat", light: "#d1d4d6", dark: "#c2c5c8", rough: 0.6, coat: 0, seed: 59 },
  hdf3: { kind: "flat", light: "#efece4", dark: "#e2ded4", rough: 0.7, coat: 0, seed: 61 },
  floorWalnut: { planks: 6, kind: "wood", light: "#7a5236", dark: "#3e2615", rough: 0.5, coat: 0.25, seed: 73 },
  floorStone: { kind: "marble", light: "#d9d6d0", dark: "#9d9890", rough: 0.35, coat: 0.2, seed: 79 },
  floorConcrete: { kind: "flat", light: "#a9a7a2", dark: "#8f8d88", rough: 0.8, coat: 0, seed: 83 },
  floorOak: { planks: 6, kind: "wood", light: "#c8a27a", dark: "#8a6642", rough: 0.55, coat: 0.2, seed: 71 },
};

import { material } from "./units";

/** A darker shade of a colour, for the pattern's dark parts. */
function shade(c: string, k: number) { return "#" + hex(c).map((v) => Math.round(v * k).toString(16).padStart(2, "0")).join(""); }
/** The look of any material: the library's own, or one made from what Ali entered for his own material. */
export function lookOf(id: string): Look {
  if (LOOKS[id]) return LOOKS[id];
  const m = material(id);
  const kind = m.kind ?? (m.grain ? "wood" : "flat");
  let seed = 7; for (const ch of id) seed = (seed * 31 + ch.charCodeAt(0)) | 0;
  return { kind, light: m.color, dark: shade(m.color, kind === "flat" ? 0.95 : kind === "marble" ? 0.6 : 0.7), rough: m.rough, coat: m.gloss ? 0.9 : 0.05, seed: Math.abs(seed) % 10_000 };
}

/** Paint a material into RGBA pixels (w × h); the grain runs along x (a board's length). */
export function paint(look: Look, w: number, h: number): Uint8ClampedArray<ArrayBuffer> {
  const px = new Uint8ClampedArray(new ArrayBuffer(w * h * 4));
  const n = noise2(look.seed), n2 = noise2(look.seed + 1);
  const L = hex(look.light), D = hex(look.dark);
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
    const u = x / w, v = y / h;
    let t: number;
    if (look.kind === "wood") {
      // a sliced log: long, nearly straight streaks (bent only a little), darker late-wood lines and fine pores
      const warp = fbm(n, u * 0.7, v * 2.5, 4) * 1.6;
      const ring = 0.5 + 0.5 * Math.sin((v * 46 + warp * 4) * Math.PI);
      const late = Math.pow(ring, 6) * 0.55;
      const streak = (fbm(n2, u * 1.5, v * 160, 3) - 0.5) * 0.5;
      const pores = n2(u * 300, v * 1400) > 0.86 ? 0.18 : 0;
      t = Math.min(1, 0.25 + late + streak + pores + (fbm(n, u * 2, v * 8, 2) - 0.5) * 0.3);
    } else if (look.kind === "marble") {
      // soft grey clouds and a few long thin veins (turbulence across the slab), like Carrara
      const turb = fbm(n, u * 2.2, v * 2.2, 6);
      const v1 = Math.pow(1 - Math.abs(Math.sin((u * 2.4 + v * 1.3 + turb * 3.2) * Math.PI)), 22) * 0.75;
      const v2 = Math.pow(1 - Math.abs(Math.sin((u * 5.5 - v * 3.8 + turb * 5) * Math.PI)), 40) * 0.35;
      t = Math.min(1, v1 + v2 + (fbm(n2, u * 4, v * 4, 5) - 0.45) * 0.18);
    } else {
      t = (n(u * 400, v * 400) - 0.5) * 0.25 + 0.1; // a fine speckle so a flat colour doesn't look printed
    }
    if (look.planks) { // floor boards: a thin dark joint between planks, and each plank a little lighter or darker
      const row = Math.floor(v * look.planks), f = v * look.planks - row;
      const end = (u + row * 0.37) % 1;
      if (f < 0.015 || end < 0.004) t = 1; else t = t * 0.85 + (n2(row * 7.1, Math.floor((u + row * 0.37) * 1)) - 0.5) * 0.3;
    }
    const c = mix(L, D, Math.max(0, Math.min(1, t)));
    const i = (y * w + x) * 4;
    px[i] = c[0]; px[i + 1] = c[1]; px[i + 2] = c[2]; px[i + 3] = 255;
  }
  return px;
}

/** A canvas with the material on it (browser only); cached per material and size. A material with a photo of a real
 *  sample shows that photo (drawn when it has loaded; `onReady` is told). */
const cache = new Map<string, HTMLCanvasElement>();
const ready = new Map<string, Promise<void>>();
/** Resolves when the swatch (with its photo, if any) is fully drawn. */
export function swatchReady(id: string, w = 256, h = 256): Promise<void> {
  swatchCanvas(id, w, h);
  return ready.get(swatchKey(id, w, h)) ?? Promise.resolve();
}
const swatchKey = (id: string, w: number, h: number) => { const m = material(id); return `${id}:${w}x${h}:${m.id === id ? m.photo?.length ?? 0 : 0}:${m.id === id ? m.color : ""}`; };
export function swatchCanvas(id: string, w = 256, h = 256, onReady?: () => void): HTMLCanvasElement | null {
  if (typeof document === "undefined") return null;
  const m = material(id);
  const key = swatchKey(id, w, h);
  const hit = cache.get(key);
  if (hit) return hit;
  const c = document.createElement("canvas");
  c.width = w; c.height = h;
  const g = c.getContext("2d");
  if (!g) return null;
  g.putImageData(new ImageData(paint(lookOf(id), w, h), w, h), 0, 0);
  if (m.photo && m.id === id) {
    const img = new Image();
    ready.set(key, new Promise<void>((ok) => {
      img.onload = () => { const s = Math.min(img.width, img.height); g.drawImage(img, (img.width - s) / 2, (img.height - s) / 2, s, s, 0, 0, w, h); onReady?.(); ok(); };
      img.onerror = () => ok(); // a broken photo keeps the drawn look
    }));
    img.src = m.photo;
  }
  cache.set(key, c);
  return c;
}
/** A data URL of the swatch (for <img> tiles). */
export function swatchUrl(id: string, size = 160): string {
  const c = swatchCanvas(id, size, size);
  try { return c ? c.toDataURL("image/jpeg", 0.85) : ""; } catch { return ""; }
}
/** Shrink a photo of a sample to a square ≤ 512 px JPEG (kept small in the library). */
export async function shrinkPhoto(file: Blob, size = 512): Promise<string> {
  const url = URL.createObjectURL(file);
  try {
    const img = await new Promise<HTMLImageElement>((ok, bad) => { const i = new Image(); i.onload = () => ok(i); i.onerror = () => bad(new Error("not_an_image")); i.src = url; });
    const s = Math.min(img.width, img.height), out = Math.min(size, s);
    const c = document.createElement("canvas"); c.width = c.height = out;
    c.getContext("2d")!.drawImage(img, (img.width - s) / 2, (img.height - s) / 2, s, s, 0, 0, out, out);
    return c.toDataURL("image/jpeg", 0.85);
  } finally { URL.revokeObjectURL(url); }
}
