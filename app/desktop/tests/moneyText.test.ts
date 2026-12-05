// Money card (U1–U6, Ali's OK 2026-12-05): every line comes from Rust's exact numbers; the screen only draws.
// Exact cases first (Ali's own example), then a generator: 10,000 cards + held-out seeds, a 2,500 sample on every run.
import { describe, expect, it } from "vitest";
import type { MoneyAsk, MoneyCard, SavedTurn } from "../src/chat";
import { apply, choiceLabel, curName, fromSaved, metaLine, moneyAskTitle, moneyCheck, moneyHidesAnswer, moneyMaths, moneyNum, moneyRate, moneyRead, moneyResult, moneySource, moneySteps, newTurn, plainShown, updatedDay } from "../src/chatText";
import { STRINGS, type Lang } from "../src/i18n";

const ISO = (x: string) => `⁨${x}⁩`;
const ALI: MoneyCard = {
  amount_text: "1.500", amount: "1,500.00", from: "EUR", to: "EGP", value: "78,967.93", rate: "52.6453",
  hops: [{ from: "EUR", to: "EGP", rate: "52.645284", back: false }], route: "direct", source: "open.er-api.com", updated: "Fri, 05 Dec 2026 00:02:31 +0000",
  second: "xe.com", old: false, read: "a spare part price", by: "model", others: [{ kind: "amount", fix: { amount: "1.5", from: "EUR", to: "EGP" } }],
};

describe("money card, exact", () => {
  it("Ali's example: 1.500 euro → 1,500.00, code's maths with the site's own rate", () => {
    expect(moneyResult("en", ALI)).toBe("1,500.00 EUR = 78,967.93 EGP");
    expect(moneyResult("ar", ALI)).toBe("١٬٥٠٠٫٠٠ يورو = ٧٨٬٩٦٧٫٩٣ جنيه");
    expect(moneyRate("en", ALI)).toBe("Rate: 1 EUR = 52.6453 EGP");
    expect(moneyRate("ar", ALI)).toBe("السعر: ١ يورو = ٥٢٫٦٤٥٣ جنيه");
    expect(moneyMaths("en", ALI)).toBe("🧮 Computed by code: 1,500.00 × 52.645284 = 78,967.93");
    expect(moneyRead("en", ALI)).toBe(`I read “${ISO("1.500")}” as 1,500.00 euro.`);
    expect(moneyRead("ar", ALI)).toBe(`قريت «${ISO("1.500")}» على إنها ١٬٥٠٠٫٠٠ يورو.`);
    expect(moneyCheck("en", ALI)).toBe(`✓✓ the same rate on ${ISO("xe.com")}`);
    expect(moneyCheck("en", { ...ALI, second: null })).toBe("✓ one site");
    expect(moneySource("en", ALI)).toBe(`${ISO("open.er-api.com")} · updated ${ISO("5 Dec 2026")}`);
    expect(choiceLabel("en", ALI.others[0])).toBe("1.5 euro → Egyptian pound");
    expect(choiceLabel("ar", ALI.others[0])).toBe("١٫٥ يورو ← جنيه");
    expect(moneySteps("en", ALI)).toEqual([]);
  });
  it("the numbers add up: 1,500 × 52.645284 = 78,967.926 → 78,967.93 (whole-number check)", () => {
    const exact = 1500n * 52645284n; // millionths
    const cents = (exact * 100n + 500000n) / 1000000n;
    expect(cents).toBe(7896793n);
  });
  it("U4: through the US dollar, step by step, ÷ then ×", () => {
    const c: MoneyCard = { ...ALI, amount_text: "100", amount: "100.00", to: "SAR", value: "407.03", rate: "4.0703", route: "via_usd", second: null, others: [],
      hops: [{ from: "USD", to: "EUR", rate: "0.921300", back: true }, { from: "USD", to: "SAR", rate: "3.750000", back: false }] };
    expect(moneySteps("en", c)).toEqual(["No direct rate, so through the US dollar, step by step:", "1. 1 USD = 0.921300 EUR", "2. 1 USD = 3.750000 SAR"]);
    expect(moneyMaths("en", c)).toBe("🧮 Computed by code: 100.00 ÷ 0.921300 × 3.750000 = 407.03");
    expect(100 / 0.9213 * 3.75).toBeCloseTo(407.0335, 3); // the example adds up
    expect(moneySteps("ar", c)[1]).toBe("١. ١ دولار = ٠٫٩٢١٣٠٠ يورو");
  });
  it("U5: the question asked back, with Ali's word kept", () => {
    const a: MoneyAsk = { why: "currency", word: "دينار", choices: [{ kind: "from", fix: { amount: "1500", from: "KWD", to: "EGP" } }] };
    expect(moneyAskTitle("ar", a)).toBe("«دينار» أنهي بلد؟");
    expect(moneyAskTitle("en", { ...a, why: "amount", word: "1.500" })).toBe("Which amount do you mean by “1.500”?");
    expect(moneyAskTitle("en", { ...a, why: "target", word: "USD" })).toBe("Convert US dollar to which currency?");
    expect(moneyAskTitle("en", { ...a, why: "newer_reason" })).toBe("I'm not sure I read it right. Which one?");
    expect(choiceLabel("en", a.choices[0])).toBe("1,500 Kuwaiti dinar → Egyptian pound");
  });
  it("who read it: Ali's pick, or code", () => {
    expect(moneyRead("en", { ...ALI, by: "ali", amount_text: "" })).toBe("Your pick.");
    expect(moneyRead("en", { ...ALI, by: "code" })).toBe(`I read “${ISO("1.500")}” as 1,500.00 euro. Read by code.`);
  });
  it("events, the saved chat and the meta line", () => {
    let tn = apply(newTurn("قطعة الغيار بـ 1.500 يورو، يعني كام جنيه؟"), { kind: "plan", job: "Tool", sure: true, model: "money", why: "money_model", unload: [] });
    tn = apply(tn, { kind: "money", card: ALI });
    tn = apply(tn, { kind: "token", text: "1,500.00 EUR = 78,967.93 EGP" });
    tn = apply(tn, { kind: "done", model: "money", finish: "stop", first_ms: 640, total_ms: 650, load_ms: 0 });
    expect(tn.money).toEqual(ALI);
    expect(moneyHidesAnswer(tn)).toBe(true);
    expect(metaLine("en", tn, {})).toBe("Money · rate from the web, maths by code · first word in 0.6 s");
    const saved: SavedTurn = { user: tn.user, answer: tn.answer, thinking: "", job: "Tool", model: "money", why: "money_model", finish: "stop", first_ms: 640, total_ms: 650, load_ms: 0, ask: null, money: ALI };
    expect(fromSaved(saved).money).toEqual(ALI);
    expect(fromSaved({ ...saved, money: undefined }).money).toBeUndefined();
    expect(moneyHidesAnswer(newTurn("x"))).toBe(false);
  });
  it("small helpers", () => {
    expect([plainShown("1500"), plainShown("1.5"), plainShown("1234567.25"), plainShown("12")]).toEqual(["1,500", "1.5", "1,234,567.25", "12"]);
    expect(moneyNum("ar", "1,234.5")).toBe("١٬٢٣٤٫٥");
    expect(curName("en", "XYZ")).toBe("XYZ");
    expect(updatedDay("Fri, 05 Dec 2026 00:02:31 +0000")).toBe("2026-12-05");
    expect(updatedDay("soon")).toBe("soon");
    expect(moneySource("en", { ...ALI, updated: "soon" })).toBe(`${ISO("open.er-api.com")} · updated ${ISO("soon")}`);
  });
  it("every money and currency line exists in both languages", () => {
    const keys = Object.keys(STRINGS.en).filter((k) => k.startsWith("money.") || k.startsWith("cur.") || k.startsWith("chat.tool.money"));
    expect(keys.length).toBeGreaterThan(35);
    for (const k of keys) expect((STRINGS.ar as Record<string, string>)[k], k).toMatch(/[؀-ۿ]/);
  });
});

// ---------- generator ----------
class R { constructor(public s: number) {} next() { this.s ^= this.s << 13; this.s ^= this.s >>> 17; this.s ^= this.s << 5; return (this.s >>> 0) / 4294967296; } below(n: number) { return Math.floor(this.next() * n); } pick<T>(xs: T[]) { return xs[this.below(xs.length)]; } }
const CODES = ["USD", "EUR", "EGP", "SAR", "AED", "GBP", "KWD", "QAR", "OMR", "BHD", "JOD", "CNY", "TRY", "JPY", "CHF", "CAD", "AUD", "INR", "RUB"];
const grp = (n: bigint) => n.toString().replace(/\B(?=(\d{3})+(?!\d))/g, ",");
const show = (cents: bigint, places: number) => places === 0 ? grp(cents) : `${grp(cents / 10n ** BigInt(places))}.${(cents % 10n ** BigInt(places)).toString().padStart(places, "0")}`;

function card(r: R): { c: MoneyCard; shape: string } {
  const from = r.pick(CODES); let to = r.pick(CODES); if (to === from) to = from === "EGP" ? "USD" : "EGP";
  const route = r.pick(["direct", "opposite", "via_usd"]);
  const places = r.pick([0, 2, 3]);
  const amt = BigInt(1 + r.below(9_999_999));
  const hops = Array.from({ length: route === "via_usd" ? 2 : 1 }, (_, k) => ({ from: route === "via_usd" ? "USD" : route === "opposite" ? to : from, to: route === "via_usd" ? (k ? to : from) : route === "opposite" ? from : to, rate: `${r.below(500)}.${String(r.below(999999)).padStart(6, "0")}`, back: route === "opposite" || (route === "via_usd" && k === 0) }));
  const c: MoneyCard = { amount_text: r.pick(["1.500", "٥ آلاف", "", "1,500", " 20k "]), amount: show(amt, 2), from, to, value: show(BigInt(r.below(1e9)), places), rate: `${r.below(300)}.${String(r.below(9999)).padStart(4, "0")}`,
    hops, route, source: "open.er-api.com", updated: r.pick(["Fri, 05 Dec 2026 00:02:31 +0000", "", "garbage"]), second: r.below(2) ? "xe.com" : null, old: r.below(3) === 0, read: r.pick(["", "دينار = كويتي", "a part price"]), by: r.pick(["model", "code", "ali"]),
    others: Array.from({ length: r.below(3) }, () => ({ kind: r.pick(["amount", "from", "to"]), fix: { amount: r.pick(["1.5", "1500", "5000"]), from: r.pick(CODES), to: r.pick(CODES) } })) };
  return { c, shape: `${route}|${places}|${c.by}|${c.amount_text}|${c.updated.slice(0, 3)}|${!!c.second}|${c.others.length}|${from.slice(0, 1)}` };
}

function check(seed: number): string {
  const r = new R(seed * 2654435761 >>> 0 || 1);
  const { c, shape } = card(r);
  for (const lang of ["en", "ar"] as Lang[]) {
    const lines = [moneyResult(lang, c), moneyRate(lang, c), moneySource(lang, c), moneyCheck(lang, c), moneyMaths(lang, c), moneyRead(lang, c), ...moneySteps(lang, c), ...c.others.map((o) => choiceLabel(lang, o))];
    for (const l of lines) {
      if (/\{\w+\}|undefined|NaN|null/.test(l)) throw new Error(`seed ${seed} ${lang}: broken line ${l}`);
      if (lang === "ar" && /[0-9]/.test(l.replace(/«[^»]*»/g, "").replace(/⁨[^⁩]*⁩/g, "").replace(/\([^)]*\)/g, ""))) throw new Error(`seed ${seed}: western digits in Arabic: ${l}`);
    }
    // the maths line holds the amount, every hop's rate in order with ÷ for the ones used the other way, and the result
    const m = moneyMaths("en", c);
    const want = [c.amount, ...c.hops.map((h) => `${h.back ? "÷" : "×"} ${h.rate}`), "=", c.value].join(" ");
    if (!m.endsWith(want)) throw new Error(`seed ${seed}: maths line ${m}`);
    if ((moneySteps(lang, c).length > 0) !== (c.route !== "direct")) throw new Error(`seed ${seed}: steps for ${c.route}`);
    // Ali's own words kept exactly
    if (c.amount_text && c.by !== "ali" && !moneyRead(lang, c).includes(c.amount_text)) throw new Error(`seed ${seed}: Ali's words lost`);
  }
  // the turn keeps the card through events and the saved chat
  const tn = apply(newTurn("x"), { kind: "money", card: c });
  if (tn.money !== c || !moneyHidesAnswer(tn)) throw new Error(`seed ${seed}: card lost`);
  return shape;
}

function run(from: number, n: number) {
  const shapes = new Set<string>();
  for (let s = from; s < from + n; s++) shapes.add(check(s));
  return shapes.size / n;
}

describe("money card, generated", () => {
  it("2,500 sample on every run", () => { expect(run(313, 2500)).toBeGreaterThan(0.6); });
  it("10,000 + held-out", () => {
    const v = run(1, 10_000);
    console.log(`money cards: shape variety ${(v * 100).toFixed(0)} %`);
    expect(v).toBeGreaterThan(0.6);
    run(7_700_001, 10_000);
  });
});
