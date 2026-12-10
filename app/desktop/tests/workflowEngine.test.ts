// Windows run 48581529678 (2026-12-10): the cached Jais engine stopped with 0xC000001D (illegal CPU instruction).
// It had been built "native" (tuned to that build machine's CPU); another machine, or Ali's laptop, may lack those
// instructions. Every engine we build ourselves must be portable (GGML_NATIVE=OFF → AVX2 baseline).
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

const yml = readFileSync(new URL("../../../.github/workflows/windows.yml", import.meta.url), "utf8");

describe("engines we build run on any modern CPU", () => {
  it("every cmake configure of a llama.cpp build turns native tuning off", () => {
    const configures = yml.split("\n").filter((l) => /cmake -S /.test(l) && /GGML_/.test(l));
    expect(configures.length).toBeGreaterThan(0);
    for (const l of configures) expect(l).toContain("-DGGML_NATIVE=OFF");
  });
  it("the Jais cache key changed with it, so no old native copy is reused", () => {
    expect(yml).toMatch(/key: jais-.*-avx2/);
  });
});
