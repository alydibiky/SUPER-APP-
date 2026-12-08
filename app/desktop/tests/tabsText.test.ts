// Tabs on the screen (TR-U5 / TR-U10): each point's words, its [times] as ▶ chips, ⚠ kept as a flag (never shown
// as checked), "0:13" → 13 s, a chat time never a ▶, and the error messages. Examples, then a generator: 2,500 HARD
// cases each run; TAB_N=10000 for the full run, TAB_SEED for a held-out set.
import { describe, expect, it } from "vitest";
import { CHAT_TABS, RECORDING_TABS, cites, points, secondsOf, tabErr, trTab, chatxTab } from "../src/tabsText";

const env = (globalThis as { process?: { env: Record<string, string | undefined> } }).process?.env ?? {};
const N = Number(env.TAB_N ?? 2500);
const SEED = Number(env.TAB_SEED ?? 777);
function rng(seed: number) { let s = seed >>> 0; return () => ((s = (s * 1664525 + 1013904223) >>> 0) / 2 ** 32); }

describe("examples (Ali's mock-up)", () => {
  it("points", () => {
    expect(points("- ألواح خشب تحت الرجول — Hany [0:13]")).toEqual([{ words: "ألواح خشب تحت الرجول — Hany", times: ["0:13"], warn: false }]);
    expect(points("- x [0:05] ⚠ time not found in the text")).toEqual([{ words: "x", times: ["0:05"], warn: true }]);
    expect(points("[0:00] Hany: the crane arrived")).toEqual([{ words: "Hany: the crane arrived", times: ["0:00"], warn: false }]);
    expect(points("- none")).toEqual([]);
    expect(points("")).toEqual([]);
    expect(cites("- a [2026-12-07 10:02] [note]")).toEqual(["2026-12-07 10:02"]);
  });
  it("seconds", () => {
    expect(secondsOf("0:13")).toBe(13);
    expect(secondsOf("1:02:05")).toBe(3725);
    expect(secondsOf("2026-12-07 10:02")).toBeNaN();
  });
  it("tabs and errors", () => {
    expect(RECORDING_TABS).toEqual(["summary", "todo", "translate"]);
    expect(CHAT_TABS).toEqual(["summary", "todo", "decisions"]);
    expect(tabErr("busy")).toBe("tab.err.busy");
    expect(tabErr("no_model")).toBe("tab.err.no_model");
    expect(tabErr("engine_down")).toBe("tab.err.no_model");
    expect(tabErr("kind")).toBe("tab.err.other");
  });
  it("preview: every cited time is a real line of the example", async () => {
    const rec = new Set(["0:00", "0:06", "0:13", "0:21"]);
    for (const k of RECORDING_TABS) for (const p of points((await trTab("p", k)).text)) for (const at of p.times) expect(rec.has(at)).toBe(true);
    for (const k of CHAT_TABS) expect(points((await chatxTab("p", k)).text).length).toBeGreaterThan(0);
  });
});

describe(`generator: ${N} HARD cases, seed ${SEED}`, () => {
  it("words, times and ⚠ come out right", () => {
    const r = rng(SEED), pick = <T,>(a: T[]) => a[Math.floor(r() * a.length)];
    const W = ["الونش", "وصل", "100 طن", "crane", "pads", "1.2 × 1.2 m", "يا باشا", "😀", "‏mark", "KWD 6,820", "بكرة", "— Hany", "٣٤", "(note)"];
    const shapes = new Set<string>();
    for (let c = 0; c < N; c++) {
      const n = 1 + Math.floor(r() * 8);
      const want: { words: string; times: string[]; warn: boolean }[] = [];
      const lines: string[] = [];
      for (let i = 0; i < n; i++) {
        const words = Array.from({ length: 1 + Math.floor(r() * 6) }, () => pick(W)).join(" ").trim();
        const chat = r() < 0.3;
        const nt = Math.floor(r() * 3);
        const times = Array.from({ length: nt }, () => chat ? `2026-12-0${1 + Math.floor(r() * 8)} ${10 + Math.floor(r() * 9)}:0${Math.floor(r() * 9)}` : r() < 0.2 ? `1:0${Math.floor(r() * 9)}:1${Math.floor(r() * 9)}` : `${Math.floor(r() * 59)}:${String(Math.floor(r() * 59)).padStart(2, "0")}`);
        const warn = r() < 0.25;
        const shape = pick(["list", "translate", "spaced"]);
        let l = shape === "translate" && times.length === 1 ? `[${times[0]}] ${words}` : `- ${words}${times.map((t) => ` [${t}]`).join("")}`;
        if (warn) l += pick([" ⚠ time not found in the text", " ⚠ not translated"]);
        if (shape === "spaced") l = "   " + l + "  ";
        lines.push(l);
        if (r() < 0.1) lines.push(pick(["", "   ", "- none"]));
        want.push({ words, times, warn });
        shapes.add(`${shape}|${nt}|${warn}|${chat}`);
      }
      const got = points(lines.join(pick(["\n", "\r\n"]).replace("\r\n", "\n")));
      expect(got, `case ${c}`).toEqual(want);
      for (const p of got) for (const t of p.times) {
        const s = secondsOf(t);
        if (t.includes("-")) expect(s).toBeNaN(); else expect(Number.isFinite(s) && s >= 0).toBe(true);
      }
    }
    expect(shapes.size).toBeGreaterThanOrEqual(30);
  });
});
