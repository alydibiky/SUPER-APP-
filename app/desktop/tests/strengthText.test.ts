// S (S-U1–S-U5): the Strength tests screen's lines + the area/level guess behind the coral "Ask Claude?".
import lib from "../src-tauri/src/lib.rs?raw";
import sample from "./fixtures/strength_sample.json";
import { describe, expect, it } from "vitest";
import { AREAS, tableOf, type StrengthView } from "../src/strength";
import { EXAMPLE, guessArea, guessLevel, shares, strengthFor, subLine, tone, weakLine, weakList, withoutLine } from "../src/strengthText";

function rng(seed: number) { let a = seed >>> 0; return () => { a = (a + 0x6d2b79f5) >>> 0; let t = a; t = Math.imul(t ^ (t >>> 15), t | 1); t ^= t + Math.imul(t ^ (t >>> 7), t | 61); return ((t ^ (t >>> 14)) >>> 0) / 4294967296; }; }
const view = (rows: number[][] | null, without?: number[][]): StrengthView => ({
  latest: rows ? { kind: "auto", at_ms: Date.parse("2026-12-06T21:10:00"), took_ms: 1, models: [], version: "", seed: 1, per_cell: 4, finished: true, results: [{ model: "auto", with_tools: tableOf(rows), without_tools: tableOf(without ?? rows) }] } : null,
  compare: null, stale: false, running: null, minutes: 40, compare_minutes: 80, models: [],
});

describe("S: strength lines", () => {
  it("the example is the mock-up, word for word, and marked as an example", () => {
    const { rows, example } = shares(null);
    expect(example).toBe(true);
    expect(rows).toEqual(EXAMPLE);
    expect(weakLine("en", rows)).toBe("Below 70 % (coral): the app suggests Ask Claude for these questions (Maths 5, Egyptian Arabic 5, Documents 5, Coding 4–5, Crane work 5).");
    expect(subLine("en", null, true)).toBe("Share right per level · with tools · example numbers until run on the PX13");
    expect(withoutLine("en", null)).toBe("Without tools: 58 % maths");
  });

  it("colours: green from 90 %, coral below 70 % (70 itself is plain)", () => {
    expect([tone(90), tone(89), tone(70), tone(69), tone(null)]).toEqual(["ok", "", "", "weak", ""]);
  });

  it("a real run replaces the example; the example never feeds Ask Claude", () => {
    expect(strengthFor("en", view(null), "What is 15% of 2600?")).toBeNull();
    const rows = EXAMPLE.map((r) => r.map(() => 95));
    rows[0][2] = 41;
    const s = strengthFor("en", view(rows), "What is 15% of 2600?");
    expect(s).toEqual({ kind: "Maths", level: 3, pct: 41 });
    expect(strengthFor("en", view(rows), "hello there")).toBeNull();
    expect(subLine("en", view(rows), true)).toMatch(/^Share right per level · with tools · run on 6 Dec 2026 \(200 answers checked by code\)$/);
  });

  it("weak list: 10,000 random tables; the spans name exactly the coral cells", () => {
    const r = rng(20261206);
    let wrong = 0;
    for (let i = 0; i < 10_000; i++) {
      const rows = AREAS.map(() => [0, 1, 2, 3, 4].map(() => (r() < 0.1 ? null : Math.floor(r() * 101))));
      const want = new Set<string>();
      rows.forEach((row, a) => row.forEach((p, l) => { if (p != null && p < 70) want.add(`${a}:${l + 1}`); }));
      const got = new Set<string>();
      const names = ["Maths", "Egyptian Arabic", "Documents", "Coding", "Crane work"];
      for (const part of weakList("en", rows).split(/, (?=[A-Z])/).filter(Boolean)) {
        const a = names.findIndex((n) => part.startsWith(n + " "));
        for (const span of part.slice(names[a].length + 1).split(", ")) {
          const [s, e] = span.split("–").map(Number);
          for (let l = s; l <= (e ?? s); l++) got.add(`${a}:${l}`);
        }
      }
      if ([...want].sort().join() !== [...got].sort().join()) wrong++;
    }
    expect(wrong).toBe(0);
  });

  it("the area/level guess, measured on 250 of the generator's own questions", () => {
    let area = 0, level = 0, near = 0;
    for (const q of sample as { area: string; level: number; text: string }[]) {
      const a = guessArea(q.text);
      if (a === q.area) area++;
      const l = guessLevel(q.area as never, q.text);
      if (l === q.level) level++;
      if (Math.abs(l - q.level) <= 1) near++;
    }
    console.log(`S guess: area ${area}/250, level exact ${level}/250, level ±1 ${near}/250`);
    expect(area).toBeGreaterThanOrEqual(238);
    expect(level).toBeGreaterThanOrEqual(225);
  });

  it("real-style questions from Ali's work land in a sensible cell", () => {
    const cases: [string, string, number][] = [
      ["ازاي أحسب ضريبة القيمة المضافة على عرض السعر؟", "arabic", 5],
      ["What is the total of this quote?", "documents", 4],
      ["الونش بياخد ٢٥٠٠ جنيه في اليوم، ٤ أيام يبقوا كام؟", "arabic", 2],
      ["Solve 3x + 7 = 22", "maths", 4],
      ["What is 15% of 2,600 KWD?", "maths", 3],
      ["A 4-leg sling lifts 24 t at 60° — tension per leg?", "crane", 5],
      ["What does print(sum(range(10))) print in python?", "coding", 3],
    ];
    for (const [q, area, level] of cases) { expect(guessArea(q)).toBe(area); expect(guessLevel(area as never, q)).toBe(level); }
  });

  it("Rust has the three commands the screen calls", () => {
    for (const c of ["strength_view", "strength_run", "strength_stop"]) expect(lib).toMatch(new RegExp(`\\b${c},`));
  });
});
