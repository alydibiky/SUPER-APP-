// 10,000 generated cases + held-out set + a 2,500 sample that changes every run, with HARD cases.
import { describe, expect, it } from "vitest";
import { gb, percent } from "../src/format";
import { localDigits } from "../src/i18n";

function rng(seed: number) {
  let x = BigInt(seed) * 0x9e3779b97f4a7c15n + 1n;
  return () => { x ^= x >> 12n; x ^= (x << 25n) & 0xffffffffffffffffn; x ^= x >> 27n; return Number((x * 0x2545f4914f6cdd1dn) & 0xfffffffffn) / 0x1000000000; };
}

function gbCase(seed: number): string {
  const r = rng(seed);
  const hard = seed % 2 === 0;
  const pick = r();
  let mb: number;
  if (hard && pick < 0.3) mb = [0, -5, NaN, Infinity, -Infinity, 0.0001, 1023.9, 1024 * 95.95, 51, 52][Math.floor(r() * 10)];
  else if (pick < 0.6) mb = Math.floor(r() * 140 * 1024);               // whole MB up to 140 GB
  else mb = Math.round(r() * 96 * 10) / 10 * 1024 + Math.floor(r() * 3) - 1; // near a tenth of a GB
  const s = gb(mb);
  // Oracle, done a different way: work in hundredths, round half up.
  const want = !Number.isFinite(mb) || mb <= 0 ? 0 : Math.round((mb * 10) / 1024) / 10;
  if (!/^\d+(\.\d)?$/.test(s)) throw new Error(`seed ${seed}: ${mb} → "${s}" is not a plain number`);
  if (Math.abs(Number(s) - want) > 1e-9) throw new Error(`seed ${seed}: ${mb} MB → ${s}, want ${want}`);
  if (s.endsWith(".0")) throw new Error(`seed ${seed}: ".0" should be dropped`);
  const ar = localDigits("ar", s);
  if (/[0-9]/.test(ar)) throw new Error(`seed ${seed}: Arabic still has 0-9: ${ar}`);
  const back = ar.replace(/[٠-٩]/g, (d) => String("٠١٢٣٤٥٦٧٨٩".indexOf(d))).replace("٫", ".");
  if (back !== s) throw new Error(`seed ${seed}: Arabic digits don't read back: ${ar}`);
  const used = r() * 120 * 1024 * (hard && r() < 0.2 ? -1 : 1);
  const budget = hard && r() < 0.1 ? [0, -1, NaN][Math.floor(r() * 3)] : 96 * 1024;
  const p = percent(used, budget);
  if (!(p >= 0 && p <= 100)) throw new Error(`seed ${seed}: bar ${p}% outside 0-100`);
  return `${s}|${Math.round(p)}`;
}

function run(from: number, to: number) {
  let pass = 0; const shapes = new Set<string>(); let first = "";
  for (let s = from; s <= to; s++) {
    try { shapes.add(gbCase(s)); pass++; } catch (e) { first ||= String(e); }
  }
  const total = to - from + 1;
  console.log(`gb ${from}..${to}: ${pass}/${total} passed, different shapes ${(shapes.size / total * 100).toFixed(1)}%`);
  return { pass, total, share: shapes.size / total * 100, first };
}

describe("GB numbers on screen", () => {
  it("10,000 main cases", () => { const r = run(1, 10_000); expect(r.first).toBe(""); expect(r.share).toBeGreaterThanOrEqual(60); });
  it("held-out set", () => { const r = run(900_001, 910_000); expect(r.first).toBe(""); expect(r.share).toBeGreaterThanOrEqual(60); });
  it("2,500 sample every run", () => {
    const start = 7_000_000 + (Math.floor(Date.now() / 1000) % 1000) * 2500;
    const r = run(start, start + 2499); expect(r.first).toBe(""); expect(r.share).toBeGreaterThanOrEqual(60);
  });
  it("Team P real numbers", () => {
    expect(gb(Math.ceil(75.8 * 1024))).toBe("75.8");
    expect(gb(96 * 1024)).toBe("96");
    expect(percent(48 * 1024, 96 * 1024)).toBe(50);
  });
});
