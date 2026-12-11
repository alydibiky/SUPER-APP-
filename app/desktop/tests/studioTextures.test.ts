// Real-looking materials (KR2): every material in the library has a look; the same seed paints the same board;
// wood and marble really show a pattern (not one flat colour); flat boards stay close to their own colour.
import { describe, expect, it } from "vitest";
import { LOOKS, paint } from "../src/studio/textures";
import { MATERIALS } from "../src/studio/units";

const stats = (px: Uint8ClampedArray) => {
  let s = 0, s2 = 0, n = 0;
  for (let i = 0; i < px.length; i += 4) { const l = 0.3 * px[i] + 0.59 * px[i + 1] + 0.11 * px[i + 2]; s += l; s2 += l * l; n++; }
  const m = s / n; return { mean: m, sd: Math.sqrt(s2 / n - m * m) };
};
const lum = (hex: string) => { const [r, g, b] = [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16)); return 0.3 * r + 0.59 * g + 0.11 * b; };

describe("studio materials look real", () => {
  it("every material in the library has a look", () => {
    for (const m of MATERIALS) expect(LOOKS[m.id], m.id).toBeDefined();
  });
  it("the same board every time; every pixel is solid", () => {
    for (const id of Object.keys(LOOKS)) {
      const a = paint(LOOKS[id], 64, 64), b = paint(LOOKS[id], 64, 64);
      expect(a).toEqual(b);
      for (let i = 3; i < a.length; i += 4) expect(a[i]).toBe(255);
    }
  });
  it("wood and marble show a pattern; flat boards stay near their colour", () => {
    for (const [id, look] of Object.entries(LOOKS)) {
      const s = stats(paint(look, 128, 128));
      if (look.kind === "flat") {
        expect(s.sd, id).toBeLessThan(6);
        expect(Math.abs(s.mean - lum(look.light)), id).toBeLessThan(15);
      } else expect(s.sd, id).toBeGreaterThan(look.kind === "marble" ? 4 : 8);
      // between its light and dark colours
      expect(s.mean, id).toBeGreaterThanOrEqual(Math.min(lum(look.light), lum(look.dark)) - 1);
      expect(s.mean, id).toBeLessThanOrEqual(Math.max(lum(look.light), lum(look.dark)) + 1);
    }
  });
  it("wood grain runs along the board (x), not across it", () => {
    for (const id of ["oak18", "walnut18"]) {
      const w = 128, px = paint(LOOKS[id], w, w);
      const at = (x: number, y: number) => px[(y * w + x) * 4];
      let along = 0, across = 0;
      for (let y = 0; y < w - 1; y++) for (let x = 0; x < w - 1; x++) { along += Math.abs(at(x + 1, y) - at(x, y)); across += Math.abs(at(x, y + 1) - at(x, y)); }
      expect(along, id).toBeLessThan(across);
    }
  });
});
