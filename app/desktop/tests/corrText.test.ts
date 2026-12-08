// L (Ali's OK L-U1–L-U5): every line of the corrections, from one place. The chip counts what code found,
// the test lines say what happened and when, every error Rust can give has plain words.
import rust from "../src-tauri/src/corrections_store.rs?raw";
import lib from "../src-tauri/src/lib.rs?raw";
import { describe, expect, it } from "vitest";
import type { Correction, CorrectionsView } from "../src/corrections";
import { checkLine, corrError, countLine, recheckAsk, recheckDone, usageLine, usedLines, versionLines, whenLine } from "../src/corrText";
import { apply, fromSaved, newTurn } from "../src/chatText";

const clean = (s: string) => s.replace(/[⁨⁩]/g, "");
const NOW = Date.parse("2026-12-06T12:00:00");
const day = (d: string) => Date.parse(d + "T10:00:00");
const c = (o: Partial<Correction>): Correction => ({ id: 1, question: "What's the Grove GMK 900 day rate in Kuwait?", wrong: "1,200 KWD", right: "850.5 KWD per day, from the Al-Sayer quote of 2 Dec", on: true, created_ms: day("2026-12-03"), updated_ms: day("2026-12-03"), used: 0, last_used_ms: 0, check: "", check_ms: 0, check_answer: "", ...o });

describe("corrections: lines", () => {
  it("L-U3: the chip under an answer, like the mock-up", () => {
    expect(usedLines("en", { used: [[3, "q"]], fixed: false })).toEqual(["📘 Used 1 of your corrections"]);
    expect(usedLines("en", { used: [[3, "q"], [4, "r"]], fixed: true })).toEqual(["📘 Used 2 of your corrections", expect.stringMatching(/rewritten with your correction/)]);
    expect(usedLines("en", undefined)).toEqual([]);
  });
  it("the event and a reopened chat show the same chip", () => {
    const live = apply(newTurn("And the Grove for 3 days?"), { kind: "corrections", used: [[3, "What's the Grove GMK 900 day rate?"]], fixed: false });
    const saved = fromSaved({ user: "x", answer: "a", thinking: "", job: "", model: "", why: "", finish: "stop", first_ms: 1, total_ms: 2, load_ms: 0, ask: null, corrections: [[3, "What's the Grove GMK 900 day rate?"]] });
    expect(usedLines("en", saved.corrections)).toEqual(usedLines("en", live.corrections));
    expect(fromSaved({ user: "x", answer: "a", thinking: "", job: "", model: "", why: "", finish: "stop", first_ms: 1, total_ms: 2, load_ms: 0, ask: null }).corrections).toBeUndefined();
  });
  it("L-U4: test results say what happened, when, and what the AI said when it failed", () => {
    expect(checkLine("en", c({ check: "pass", check_ms: day("2026-12-05") }), NOW)).toEqual({ text: "✓ Test passed 5 Dec", tone: "ok" });
    const f = checkLine("en", c({ check: "fail", check_ms: day("2026-12-05"), check_answer: "The crane\n driver   signs." }), NOW);
    expect(f).toEqual({ text: "✗ Test failed 5 Dec: the AI answered “The crane driver signs.”", tone: "bad" });
    expect(checkLine("en", c({ check: "fail", check_answer: "x".repeat(400) }), NOW).text.length).toBeLessThan(200);
    expect(checkLine("en", c({ check: "no_answer", check_ms: day("2026-12-05") }), NOW).text).toMatch(/wasn't ready/);
    expect(checkLine("en", c({}), NOW).text).toBe("Not tested yet");
    expect(checkLine("en", c({ on: false, check: "pass" }), NOW).text).toMatch(/^Off/);
    expect(whenLine("en", day("2025-12-31"), NOW)).toBe("31 Dec 2025");
  });
  it("usage, count, and the run-again ask add up (≈ 40 s a question, rounded up)", () => {
    expect(usageLine("en", c({ used: 4 }), NOW)).toBe("used 4 times · saved 3 Dec");
    expect(usageLine("en", c({ used: 1 }), NOW)).toBe("used once · saved 3 Dec");
    expect(countLine("en", 1)).toMatch(/^1 correction ·/);
    expect(countLine("en", 1200)).toMatch(/^1,?200 corrections/);
    const v = (n: number, off = 0): CorrectionsView => ({ items: [...Array(n)].map((_, i) => c({ id: i, on: i >= off })), checked_with: "0.1.0 · brain", now_with: "0.1.0 · brain" });
    expect(recheckAsk("en", v(3))).toBe("Ask the AI each of these 3 questions again now? It takes about 2 min and the chat waits meanwhile.");
    expect(recheckAsk("en", v(1))).toBe("Ask the AI this question again now? It takes about 1 min and the chat waits meanwhile.");
    expect(recheckAsk("en", v(60, 10))).toMatch(/these 50 questions .*about 34 min/);
    expect(recheckDone("en", [2, 1, 0])).toBe("2 passed · 1 failed · 0 not run");
  });
  it("after an update, the screen says a new test is due", () => {
    const base: CorrectionsView = { items: [c({})], checked_with: "0.1.0 · brain", now_with: "0.1.0 · brain" };
    expect(versionLines("en", base).map(clean)).toEqual(["Last tested with app 0.1.0 · brain"]);
    expect(versionLines("en", { ...base, now_with: "0.1.1 · brain" })[1]).toMatch(/changed since the last test/);
    expect(versionLines("en", { ...base, checked_with: "" })).toEqual([expect.stringMatching(/changed since/)]);
    expect(versionLines("en", { ...base, items: [], checked_with: "" })).toEqual([]);
  });
  it("every error code Rust can give has plain words, never a placeholder", () => {
    const codes = new Set([...rust.matchAll(/CorrError::\w+(?:\([^)]*\))? => (?:format!\()?"([a-z_]+)/g)].map((m) => m[1]));
    for (const m of lib.matchAll(/Err\("([a-z_]+)"\.(?:into|to_string)\(\)\)/g)) codes.add(m[1]);
    ["no_engine", "busy", "disk"].forEach((x) => expect(codes.has(x), x).toBe(true));
    expect(codes.size).toBeGreaterThan(6);
    const words = new Set<string>();
    for (const code of codes) {
      const l = corrError("en", code === "secret" ? "secret:password" : code);
      expect(l, code).not.toMatch(/\{\w+\}|undefined/);
      words.add(l);
    }
    expect(corrError("en", "secret:card")).toMatch(/never kept/);
    expect(corrError("en", "something new")).toMatch(/couldn't be read/);
  });
});
