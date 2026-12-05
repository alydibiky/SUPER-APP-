// U1 bank line (Ali's OK on the money page, 2026-12-05): the screen only draws Rust's numbers.
// Exact cases, then a generator: 10,000 lines (EN/AR) + held-out seeds; every number must come back unchanged.
import { describe, expect, it } from "vitest";
import type { MoneyCard } from "../src/chat";
import { moneyBank } from "../src/chatText";

const ISO = (x: string) => `⁨${x}⁩`;
const CARD: MoneyCard = {
  amount_text: "5000", amount: "5,000.00", from: "EUR", to: "EGP", value: "265,500.00", rate: "53.1000",
  hops: [], route: "direct", source: "open.er-api.com", updated: "", second: null, old: false, read: "", by: "model", others: [],
  bank: { site: "nbe.com.eg", foreign: "EUR", buy: "53.00", sell: "53.20", low: "265,000.00", high: "266,000.00" },
};

describe("bank line, exact", () => {
  it("Ali's U1 example", () => {
    expect(moneyBank("en", CARD)).toBe(`🏦 At the bank (${ISO("nbe.com.eg")}): buy 53.00 / sell 53.20 → 265,000.00 to 266,000.00 EGP`);
    expect(moneyBank("ar", CARD)).toBe(`🏦 في البنك (${ISO("nbe.com.eg")}): شراء ٥٣٫٠٠ / بيع ٥٣٫٢٠ ← من ٢٦٥٬٠٠٠٫٠٠ لـ ٢٦٦٬٠٠٠٫٠٠ جنيه`);
  });
  it("no bank found → no line (never an invented one)", () => {
    expect(moneyBank("en", { ...CARD, bank: null })).toBe("");
    expect(moneyBank("ar", { ...CARD, bank: undefined })).toBe("");
  });
});

function rng(s: number) { let x = s * 2654435761 >>> 0 || 1; return () => { x ^= x << 13; x >>>= 0; x ^= x >>> 17; x ^= x << 5; x >>>= 0; return x; }; }
const back = (s: string) => s.replace(/[٠-٩]/g, (d) => String(d.charCodeAt(0) - 0x660)).replace(/٫/g, ".").replace(/٬/g, ",");
const group = (n: number) => n.toString().replace(/\B(?=(\d{3})+(?!\d))/g, ",");

function run(from: number, n: number) {
  let bad = 0;
  for (let s = from; s < from + n; s++) {
    const r = rng(s);
    const money = () => `${group(r() % 10_000_000)}.${String(r() % 100).padStart(2, "0")}`;
    const to = ["EGP", "USD", "EUR", "SAR", "KWD"][r() % 5];
    const bank = { site: ["nbe.com.eg", "cbe.org.eg", "banquemisr.com"][r() % 3], foreign: "USD", buy: money(), sell: money(), low: money(), high: money() };
    for (const lang of ["en", "ar"] as const) {
      const line = back(moneyBank(lang, { ...CARD, to, bank }));
      const ok = [bank.buy, bank.sell, bank.low, bank.high].every((v) => line.includes(v)) && line.includes(ISO(bank.site));
      if (!ok) bad++;
    }
  }
  return bad;
}

describe("bank line, generator", () => {
  it("2,500 sample: every number shown exactly as Rust gave it", () => expect(run(1, 2_500)).toBe(0));
  it("10,000 main + 10,000 held-out", () => { expect(run(10_000, 10_000)).toBe(0); expect(run(900_000, 10_000)).toBe(0); });
});
