// Sign documents, the screen's exact parts (SD1–SD6): the kept signatures (last used first, no twins, the old one
// moved in), the photo's paper removed (HARD generator: paper brightness, shadows, grain, ink colours, sizes), the
// signature fitted / moved / resized (never off the page, never squashed), and the words of the "same / changed" line
// (a re-save is NOT changed). 2,500 per run; SIGN_N=10000 for the full run, SIGN_SEED for a held-out set.
import { describe, expect, it } from "vitest";
import { alphaBox, drop, fitIn, inkOnly, keep, MAX_SIGNS, moveRect, MIN_W, readSigns, sizeRect, used, verdict, SIGNS_KEY, type KeptSign } from "../src/sign";
import { t } from "../src/i18n";

const env = (globalThis as { process?: { env: Record<string, string | undefined> } }).process?.env ?? {};
const N = Number(env.SIGN_N ?? 2500);
const SEED = Number(env.SIGN_SEED ?? 909);
function rng(seed: number) { let s = seed >>> 0; return () => ((s = (s * 1664525 + 1013904223) >>> 0) / 2 ** 32); }
const PNG = (n: number) => "data:image/png;base64," + "iVBORw0KGgo" + "A".repeat(n);

describe("kept signatures (SD1)", () => {
  it("last used first, the same picture kept once, at most six, the old single one moved in", () => {
    const store: Record<string, string> = { sa_pdf_sign: PNG(1) };
    let l = readSigns((k) => store[k] ?? null);
    expect(l.map((x) => x.id)).toEqual(["s-old"]);
    for (let i = 2; i < 10; i++) l = keep(l, { id: "s" + i, how: "draw", img: PNG(i), used: i * 10 });
    expect(l.length).toBe(MAX_SIGNS);
    expect(l[0].id).toBe("s9");
    l = used(l, "s5", 1000);
    expect(l[0].id).toBe("s5");
    l = keep(l, { id: "twin", how: "type", img: PNG(5), used: 2000 });
    expect(l.filter((x) => x.img === PNG(5)).length).toBe(1);
    expect(drop(l, "twin").some((x) => x.id === "twin")).toBe(false);
    store[SIGNS_KEY] = JSON.stringify(l);
    expect(readSigns((k) => store[k] ?? null).length).toBeLessThanOrEqual(MAX_SIGNS);
  });
  it("a damaged or strange list never crashes and never keeps a non-picture", () => {
    for (const raw of ["{", "null", "[1,2]", JSON.stringify([{ id: 1, how: "draw", img: "javascript:alert(1)" }]), JSON.stringify([{ id: 1, how: "paint", img: PNG(3) }])]) {
      expect(readSigns((k) => (k === SIGNS_KEY ? raw : null))).toEqual([]);
    }
  });
});

/** A photo of a signature on paper: the paper's brightness, a shadow across it, grain, the ink's colour and width. */
function photo(r: () => number) {
  const w = 40 + Math.floor(r() * 160), h = 20 + Math.floor(r() * 80);
  const px = new Uint8ClampedArray(w * h * 4);
  const paper = 150 + r() * 105, shadow = r() < 0.4 ? 0.12 * r() : 0, grain = r() * 10;
  const tint = [r() * 12 - 6, r() * 12 - 6, r() * 12 - 6];
  const inkC = r() < 0.5 ? [20, 30, 120] : r() < 0.5 ? [15, 15, 15] : [60, 40, 140];
  const inkK = 0.15 + r() * 0.3; // ink brightness as a share of the paper's
  const clear = r() < 0.15; // HARD: a drawing sent from the phone (see-through, no paper)
  const pencil = !clear && r() < 0.2, pencilK = 0.5 + r() * 0.15; // HARD: pencil, grey at 50–65 % of the paper
  const truth = new Uint8Array(w * h);
  const hasInk = r() < 0.9;
  // ink: one or two strokes kept away from the edges (the paper's brightness is taken from the edges)
  if (hasInk) {
    const strokes = 1 + Math.floor(r() * 2), thick = 1 + Math.floor(r() * 3);
    for (let s = 0; s < strokes; s++) {
      const y0 = h * (0.3 + r() * 0.4), amp = h * 0.15 * r(), f = 0.05 + r() * 0.3;
      for (let x = Math.floor(w * 0.2); x < w * 0.8; x++) {
        const yc = Math.round(y0 + amp * Math.sin(x * f));
        for (let d = -thick; d <= thick; d++) { const y = yc + d; if (y > 2 && y < h - 3) truth[y * w + x] = 1; }
      }
    }
  }
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
    const i = (y * w + x) * 4;
    const sh = 1 - shadow * (x / w);
    const n = (r() - 0.5) * grain;
    if (truth[y * w + x] && pencil) {
      const g = paper * sh * pencilK + n;
      px[i] = g; px[i + 1] = g; px[i + 2] = g;
    } else if (truth[y * w + x]) {
      const k = inkK * paper / 100;
      px[i] = inkC[0] * k + n; px[i + 1] = inkC[1] * k + n; px[i + 2] = inkC[2] * k + n;
    } else {
      px[i] = paper * sh + tint[0] + n; px[i + 1] = paper * sh + tint[1] + n; px[i + 2] = paper * sh + tint[2] + n;
    }
    px[i + 3] = 255;
    if (clear) { // the phone's drawing: no paper, the ink only (anti-aliased edges half see-through)
      if (truth[y * w + x]) { px[i] = inkC[0]; px[i + 1] = inkC[1]; px[i + 2] = inkC[2]; px[i + 3] = 255; }
      else { px[i] = 0; px[i + 1] = 0; px[i + 2] = 0; px[i + 3] = 0; }
    }
  }
  return { px, w, h, truth, hasInk, shape: `${clear ? "phone" : pencil ? "pencil" : "pen"}-${shadow ? "shadow" : "flat"}-${paper < 200 ? "grey" : "white"}-${grain > 5 ? "grain" : "clean"}` };
}

function runPhotos(seed: number, n: number, fn = inkOnly) {
  const r = rng(seed);
  const bad: string[] = [];
  const shapes = new Set<string>();
  for (let c = 0; c < n; c++) {
    const p = photo(r);
    shapes.add(p.shape + (p.hasInk ? "" : "-noink"));
    const box = fn(p.px, p.w, p.h);
    let miss = 0, extra = 0, inkN = 0;
    for (let k = 0; k < p.w * p.h; k++) {
      const kept = p.px[k * 4 + 3] > 0;
      if (p.truth[k]) { inkN++; if (!kept) miss++; } else if (kept) extra++;
    }
    if (!p.hasInk) { if (box !== null || extra) bad.push(`#${c} no ink: box ${box} extra ${extra}`); continue; }
    if (!box) { bad.push(`#${c} ink lost (${p.shape})`); continue; }
    if (miss > inkN * 0.02 || extra > 0) bad.push(`#${c} ${p.shape}: missed ${miss}/${inkN}, paper kept ${extra}`);
  }
  return { bad, shapes };
}

describe("photo of paper → only the ink (SD1)", () => {
  it(`${N} HARD photos: every ink pixel kept (≥ 98 %), no paper kept, no ink → nothing`, () => {
    const { bad, shapes } = runPhotos(SEED, N);
    expect(bad.slice(0, 5)).toEqual([]);
    expect(shapes.size).toBeGreaterThanOrEqual(8);
  });
  it("a fixed cut that ignores the paper's brightness is caught", () => {
    const fixed = (px: Uint8ClampedArray, w: number, h: number) => {
      let any = false;
      for (let i = 0; i < w * h * 4; i += 4) { if (px[i] + px[i + 1] + px[i + 2] < 3 * 200) any = true; else px[i + 3] = 0; }
      return any ? [0, 0, w, h] : null;
    };
    expect(runPhotos(5, 300, fixed).bad.length).toBeGreaterThan(0);
  });
  it("alphaBox finds what was drawn", () => {
    const px = new Uint8ClampedArray(10 * 5 * 4);
    expect(alphaBox(px, 10, 5)).toBeNull();
    px[(2 * 10 + 3) * 4 + 3] = 255; px[(4 * 10 + 7) * 4 + 3] = 255;
    expect(alphaBox(px, 10, 5)).toEqual([3, 2, 8, 5]);
  });
});

describe("placing, moving, resizing (SD2)", () => {
  it(`${N} random signatures: fitted inside the spot with its own shape; moved and resized never off the page or squashed`, () => {
    const r = rng(SEED + 1);
    const bad: string[] = [];
    for (let c = 0; c < N; c++) {
      const pw = [595, 612, 842, 420][Math.floor(r() * 4)], ph = [842, 792, 595][Math.floor(r() * 3)];
      const spot = [r() * (pw - 150), r() * (ph - 44)]; spot.push(spot[0] + 150, spot[1] + 44);
      const iw = 10 + r() * 900, ih = 10 + r() * 300;
      const f = fitIn(spot, iw, ih);
      const fw = f[2] - f[0], fh = f[3] - f[1];
      if (f[0] < spot[0] - 0.02 || f[2] > spot[2] + 0.02 || f[1] < spot[1] - 0.02 || f[3] > spot[3] + 0.02) bad.push(`#${c} fit outside`);
      if (Math.abs(fw / fh - iw / ih) > 0.02 * (iw / ih) + 0.01) bad.push(`#${c} fit squashed`);
      const dx = (r() - 0.5) * 2 * pw, dy = (r() - 0.5) * 2 * ph;
      const m = moveRect(f, dx, dy, pw, ph);
      if (m[0] < -0.01 || m[1] < -0.01 || m[2] > pw + 0.01 || m[3] > ph + 0.01) bad.push(`#${c} moved off the page ${m}`);
      if (Math.abs((m[2] - m[0]) - fw) > 0.02 || Math.abs((m[3] - m[1]) - fh) > 0.02) bad.push(`#${c} move changed size`);
      const s = sizeRect(m, (r() - 0.5) * 2 * pw, pw, ph);
      const sw = s[2] - s[0], sh = s[3] - s[1];
      if (s[2] > pw + 0.02 || s[3] > ph + 0.02) bad.push(`#${c} resized off the page ${s} (${pw}x${ph})`);
      if (sw < Math.min(MIN_W, fw) - 0.02) bad.push(`#${c} resized too small ${sw}`);
      if (Math.abs(sw / sh - fw / fh) > 0.02 * (fw / fh) + 0.02) bad.push(`#${c} resize squashed`);
      if (s[0] !== m[0] || s[1] !== m[1]) bad.push(`#${c} resize moved its corner`);
    }
    expect(bad.slice(0, 5)).toEqual([]);
  });
});

describe("the line at the top / Check PDFs (SD4, SD5)", () => {
  const rec = { rid: "r", name: "KOC permit (signed).pdf", at: "2026-12-08T10:41:05", who: "Ali", pages: [1] };
  const say = (s: Parameters<typeof verdict>[0]) => { const v = verdict(s); return [v.tone, t("en", v.key as never, v.vars)]; };
  it("same, a re-save and a title-only change all read 'Same as signed' in green", () => {
    for (const state of ["same", "resaved", "metadata_only"] as const) expect(say({ state, record: rec })).toEqual(["ok", "✓ Same as signed (08-12-2026)"]);
  });
  it("changed names the pages, in coral", () => {
    expect(say({ state: "changed", pages_changed: [2], pages_added: 0, pages_removed: 0, record: rec })).toEqual(["bad", "⚠ Changed after signing: page 2"]);
    expect(say({ state: "changed", pages_changed: [1, 3], record: rec })).toEqual(["bad", "⚠ Changed after signing: pages 1, 3"]);
    expect(say({ state: "changed", pages_changed: [], pages_added: 1, record: rec })).toEqual(["bad", "⚠ Changed after signing: 1 page(s) added"]);
    expect(say({ state: "changed", pages_changed: [], pages_added: 0, pages_removed: 2, record: rec })).toEqual(["bad", "⚠ Changed after signing: 2 page(s) removed"]);
  });
  it("before signing, an edited record, not signed, unreadable", () => {
    expect(say({ state: "before_signing", record: rec })[0]).toBe("plain");
    expect(say({ state: "trail_broken", line: 2 })).toEqual(["bad", "⚠ The signing record on this laptop was edited (line 2). It can't vouch for this file."]);
    expect(say({ state: "not_signed" })).toEqual(["plain", "Not one you signed in this app."]);
    expect(say({ state: "unreadable" })[0]).toBe("bad");
  });
  it("the law line is word for word what Ali OK'd (SD6)", () => {
    expect(t("en", "sg.law" as never)).toBe("This signature shows if the file is changed later. For a fully binding e-signature in Egypt, use a licensed provider.");
  });
});

export type { KeptSign };
