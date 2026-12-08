// DOC-U4: the LibreOffice card's lines. Every failure code office.rs can send must have plain words.
import rust from "../src-tauri/src/office.rs?raw";
import { describe, expect, it } from "vitest";
import { askLine, failLine, officeLine, progressLine, sizeMb } from "../src/officeText";
import { PREVIEW_OFFER } from "../src/office";

describe("LibreOffice card", () => {
  it("says why there are no page pictures, and nothing for other reasons", () => {
    expect(officeLine("en", "office_missing")).toMatch(/LibreOffice/);
    expect(officeLine("en", "office_slow")).toMatch(/code only/);
    expect(officeLine("en", "office_failed")).toMatch(/code only/);
    expect(officeLine("en", "")).toBeNull();
    expect(officeLine("en", undefined)).toBeNull();
  });
  it("the question shows version, size and licence before anything is downloaded", () => {
    const l = askLine("en", PREVIEW_OFFER);
    expect(l).toContain(PREVIEW_OFFER.version);
    expect(l).toContain("357 MB");
    expect(l).toContain("MPL-2.0");
    expect(l).not.toMatch(/\{\w+\}/);
  });
  it("sizes and progress add up", () => {
    expect(sizeMb("en", 357_000_000)).toBe("357 MB");
    expect(sizeMb("en", 10)).toBe("1 MB");
    expect(progressLine("en", { phase: "downloading", have: 178_500_000, total: 357_000_000, error: "" })).toContain("179 MB of 357 MB (50%)");
    expect(progressLine("en", { phase: "downloading", have: 0, total: 0, error: "" })).toContain("(0%)");
  });
  it("every error code in office.rs has its own plain line (never the generic one)", () => {
    const codes = new Set<string>();
    for (const m of rust.matchAll(/(?:Err\(|ok_or\(|map_err\(\|[^|]*\|\s*)(?:format!\()?"([a-z_]+)/g)) codes.add(m[1]);
    for (const m of rust.matchAll(/=> "([a-z_]+)"\.to_string\(\)/g)) codes.add(m[1]);
    expect(codes.size).toBeGreaterThanOrEqual(10);
    for (const c of codes) {
      if (c === "metadata") continue; // only inside offer(): falls back to the .sha256 file
      expect(failLine("en", c), c).not.toMatch(/didn't work \(/);
    }
  });
  it("network / disk / unpack details are grouped; unknown codes are shown, not hidden", () => {
    expect(failLine("en", "network: Timeout")).toMatch(/connection/);
    expect(failLine("en", "disk: denied")).toMatch(/disk/);
    expect(failLine("en", "unpack: msiexec exit 1603")).toMatch(/Unpacking/);
    expect(failLine("en", "weird")).toBe("It didn't work (weird).");
    expect(failLine("en", "x".repeat(300)).length).toBeLessThan(120);
  });
});
