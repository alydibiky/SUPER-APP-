// Windows sees "Home3D.tsx" and "home3d.ts" as the same name; the installer build failed on exactly that (run
// 48858012399). No two files in the app may differ only by capital letters (ignoring the ending).
import { describe, expect, it } from "vitest";

const files = [...Object.keys(import.meta.glob("../src/**/*")), ...Object.keys(import.meta.glob("./**/*"))];
describe("file names", () => {
  it("no two files differ only by capital letters (Windows treats them as one)", () => {
    expect(files.length).toBeGreaterThan(100);
    const seen = new Map<string, string>();
    for (const f of files) {
      const key = f.replace(/\.tsx?$/, "").toLowerCase(); // "./x" imports x.ts or x.tsx: those two endings count as one
      expect(seen.get(key) ?? f, `${f} vs ${seen.get(key)}`).toBe(f);
      seen.set(key, f);
    }
  });
  it("would catch the old clash", () => {
    const k = (f: string) => f.replace(/\.(tsx?)$/, "").toLowerCase();
    expect(k("../src/home/Home3D.tsx")).toBe(k("../src/home/home3d.ts"));
  });
});
