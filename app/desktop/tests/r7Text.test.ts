// R7 on screen (Ali's OK 2026-12-05): what each search site did, the merge, how paragraphs were picked,
// the searching card's title (depth + round), the "saved" tag, Settings lines. Exact cases in English and
// Arabic, broken details from a newer/older engine, and a 10,000-case generator (+ held-out + 2,500).
import { describe, expect, it } from "vitest";
import type { ChatEvent } from "../src/chat";
import { apply, fromSaved, resendOpts, meaningLine, newTurn, savedLine, savedSetLine, searchingTitle, sizeText, stepLines } from "../src/chatText";
import { STRINGS, type Lang } from "../src/i18n";

const LANGS: Lang[] = ["en", "ar"];
const noPlaceholder = (s: string) => !/\{\w+\}/.test(s);
const hasArabic = (s: string) => /[؀-ۿ]/.test(s);

describe("R1: what each search site did", () => {
  it("results, refusals and the merge, in both languages", () => {
    expect(stepLines("en", "engines", "duckduckgo:8,yahoo:8|both:5|merged:11")).toEqual(["DuckDuckGo: 8 results · Yahoo: 8 results", "Merged: 11 pages (5 found by both → first)"]);
    expect(stepLines("en", "engines", "duckduckgo:6,yahoo:blocked,mojeek:7|both:0|merged:13")).toEqual(["DuckDuckGo: 6 results · Yahoo: refused · Mojeek: 7 results", "Merged: 13 pages (0 found by both → first)"]);
    const ar = stepLines("ar", "engines", "duckduckgo:8,yahoo:offline|both:0|merged:8");
    expect(ar[0]).toBe("DuckDuckGo: ٨ نتيجة · Yahoo: مفيش نت");
    expect(ar[1]).toBe("بعد الجمع: ٨ صفحة (٠ لقاهم الاتنين ← الأول)");
  });
  it("an older saved step (no merged count) still shows the sites, never a broken line", () => {
    expect(stepLines("en", "engines", "duckduckgo:8,yahoo:4|both:3")).toEqual(["DuckDuckGo: 8 results · Yahoo: 4 results"]);
    expect(stepLines("en", "engines", "weird:what|both:x")).toEqual(["weird: not answering"]);
  });
});

describe("R3: how the paragraphs were picked (always said)", () => {
  it("by meaning, by words with the reason, or the fallback", () => {
    expect(stepLines("en", "meaning", "on:6")).toEqual(["Best 6 paragraphs picked by meaning"]);
    expect(stepLines("ar", "meaning", "on:6")).toEqual(["أحسن ٦ فقرات اتختاروا بالمعنى"]);
    expect(stepLines("en", "meaning", "words:not_downloaded:4")[0]).toContain("isn't downloaded");
    expect(stepLines("en", "meaning", "words:no_room:4")[0]).toContain("not enough free memory");
    expect(stepLines("en", "meaning", "words:failed:4")[0]).toContain("didn't start");
    expect(stepLines("en", "meaning", "off:engine stopped")).toEqual(["The meaning model failed, so shared words were used"]);
    expect(stepLines("en", "meaning", "")).toEqual(["The meaning model failed, so shared words were used"]);
  });
});

describe("R2: the searching card's title", () => {
  const web = (depth: string | undefined, picked: boolean, rounds: number, roundSteps: number) =>
    ({ query: "q", depth, picked, rounds, steps: Array.from({ length: roundSteps }, (_, k): [string, string] => ["round", `${k + 2}/${rounds}`]) });
  it("depth, who picked it, and the round now", () => {
    expect(searchingTitle("en", web("balanced", false, 3, 1))).toBe("Searching · Balanced (auto) · round 2 of 3");
    expect(searchingTitle("en", web("deep", true, 5, 0))).toBe("Searching · Deep (your pick) · round 1 of 5");
    expect(searchingTitle("en", web("speed", true, 1, 0))).toBe("Searching · Speed (your pick)");
    expect(searchingTitle("ar", web("balanced", false, 3, 1))).toBe("بيدوّر · متوازن (تلقائي) · جولة ٢ من ٣");
    expect(searchingTitle("en", web("balanced", false, 3, 9))).toBe("Searching · Balanced (auto) · round 3 of 3"); // never past the limit
    expect(searchingTitle("en", web(undefined, false, 3, 0))).toBe("Searching the web…"); // older engine
  });
  it("round steps: new 2/3 and old 2", () => {
    expect(stepLines("en", "round", "2/3")).toEqual(["Searching again (round 2 of 3) for what's missing"]);
    expect(stepLines("ar", "round", "2/3")).toEqual(["بيدوّر تاني (الجولة ٢ من ٣) على اللي ناقص"]);
    expect(stepLines("en", "round", "2")).toEqual(["Searching again (round 2) for what's missing"]);
  });
});

describe("R6: saved on this laptop", () => {
  const at = new Date(2026, 11, 5, 10, 42).getTime() / 1000; // local 10:42
  it("new, from saved with its age, and stale", () => {
    expect(savedLine("en", { from_saved: 0, fetched: 3, oldest: 0, stale: false }, at)).toBe("saved on this laptop");
    expect(savedLine("en", { from_saved: 3, fetched: 0, oldest: at, stale: false }, at + 2 * 3600 + 59)).toBe("saved \u206810:42\u2069 · 2 h ago");
    expect(savedLine("ar", { from_saved: 3, fetched: 0, oldest: at, stale: false }, at + 2 * 3600)).toBe("اتسيّفت \u2068١٠:٤٢\u2069 · من ٢ ساعة");
    expect(savedLine("en", { from_saved: 1, fetched: 0, oldest: at, stale: false }, at + 600)).toBe("saved \u206810:42\u2069 · just now");
    expect(savedLine("en", { from_saved: 1, fetched: 0, oldest: at, stale: true }, at + 3 * 86400)).toBe("saved \u206810:42\u2069 · 3 days ago · may be old (no internet now)");
    expect(savedLine("en", { from_saved: 0, fetched: 0, oldest: 0, stale: false }, at)).toBe("");
    expect(savedLine("en", undefined, at)).toBe("");
    expect(savedLine("en", { from_saved: 1, fetched: 0, oldest: at + 999, stale: false }, at)).toBe("saved \u2068" + new Date((at + 999) * 1000).toTimeString().slice(0, 5) + "\u2069 · just now"); // clock moved back: never "-1 h"
  });
  it("the event and a reopened chat keep it; an unknown event never blanks the turn", () => {
    let tn = apply(newTurn("x"), { kind: "searching", query: "a · b", reason: "asked", depth: "deep", picked: true, rounds: 5 });
    tn = apply(tn, { kind: "web_saved", from_saved: 2, fetched: 1, oldest: 100, stale: false });
    expect(tn.web?.saved).toEqual({ from_saved: 2, fetched: 1, oldest: 100, stale: false });
    expect(tn.web?.depth).toBe("deep");
    expect(apply(tn, { kind: "something_new" } as unknown as ChatEvent)).toBe(tn);
    const back = fromSaved({ user: "x", answer: "y", thinking: "", job: "", model: "", why: "", finish: "stop", first_ms: 1, total_ms: 2, load_ms: 0, ask: null,
      web: { query: "q", at: "", sources: [], failed: null, saved: { from_saved: 1, fetched: 0, oldest: 5, stale: true } } });
    expect(back.web?.saved?.stale).toBe(true);
  });
});

describe("R2: Ali's depth pick survives the web card and Search again", () => {
  it("kept, and Auto stays Auto", () => {
    expect(resendOpts(newTurn("x", "deep"))).toEqual({ depth: "deep" });
    expect(resendOpts(newTurn("x", "speed"), { refresh: true })).toEqual({ depth: "speed", refresh: true });
    expect(resendOpts(newTurn("x"), { refresh: true })).toEqual({ refresh: true });
    expect(resendOpts(newTurn("x"))).toEqual({});
  });
});

describe("Settings lines", () => {
  it("sizes, saved count, meaning model states", () => {
    expect(sizeText("en", 4_100_000)).toBe("4.1 MB");
    expect(sizeText("ar", 4_100_000)).toBe("٤٫١ ميجا");
    expect(sizeText("en", 132_439_008)).toBe("132 MB");
    expect(sizeText("en", -5)).toBe("0.0 MB");
    expect(savedSetLine("en", 23, 4_100_000)).toBe("Saved searches: 23 saved pages · 4.1 MB · on this laptop only");
    expect(savedSetLine("en", 0, 0)).toBe("Saved searches: none yet");
    const m = { name: "multilingual-e5-small Q8_0", size_mb: 127, state: "missing", have_mb: 0 };
    expect(meaningLine("en", m)).toBe("Meaning model (multilingual-e5-small Q8_0, 127 MB): not downloaded");
    expect(meaningLine("en", { ...m, state: "downloading", have_mb: 40 })).toBe("Meaning model (multilingual-e5-small Q8_0, 127 MB): downloading 40 MB of 127 MB");
    expect(meaningLine("en", { ...m, state: "installed" })).toContain("ready ✓");
    expect(meaningLine("ar", { ...m, state: "failed" })).toBe("موديل المعاني (multilingual-e5-small Q8_0، ١٢٧ ميجا): التحميل فشل");
  });
});

// ---------- generator: any detail the engine might send gives clean lines in both languages ----------
function rng(seed: number) {
  let a = seed >>> 0;
  const next = () => { a = (a + 0x6d2b79f5) >>> 0; let t = a; t = Math.imul(t ^ (t >>> 15), t | 1); t ^= t + Math.imul(t ^ (t >>> 7), t | 61); return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };
  return { next, int: (lo: number, hi: number) => lo + Math.floor(next() * (hi - lo + 1)), pick: <T,>(xs: readonly T[]) => xs[Math.floor(next() * xs.length)] };
}
const SITES = ["duckduckgo", "yahoo", "mojeek", "wikipedia", "wikipedia-ar"];
const OUT = ["blocked", "offline", "service"];
function oneCase(seed: number): string | null {
  const r = rng(seed);
  const lang = r.pick(LANGS);
  let step: string, detail: string, want: string[] = [];
  const kind = r.int(0, 3);
  if (kind === 0) {
    const n = r.int(1, 3);
    const parts = Array.from({ length: n }, () => { const s = r.pick(SITES); const ok = r.next() < 0.7; const k = r.int(0, 20); want.push(ok ? String(k) : ""); return `${s}:${ok ? k : r.pick(OUT)}`; });
    const both = r.int(0, 10), merged = r.int(0, 24);
    step = "engines"; detail = `${parts.join(",")}|both:${both}|merged:${merged}`;
    const lines = stepLines(lang, step, detail);
    if (lines.length !== 2) return `engines lines ${lines.length}`;
    if ((lines[0].match(/·/g) ?? []).length !== n - 1) return "one part per site";
  } else if (kind === 1) {
    const how = r.pick(["on", "words", "off"]);
    step = "meaning"; detail = how === "on" ? `on:${r.int(0, 40)}` : how === "words" ? `words:${r.pick(["not_downloaded", "no_room", "failed"])}:${r.int(0, 40)}` : `off:${r.pick(["x", "engine: 500", ""])}`;
  } else if (kind === 2) {
    const of = r.int(2, 5); step = "round"; detail = r.next() < 0.8 ? `${r.int(2, of)}/${of}` : String(r.int(2, 5));
  } else {
    step = r.pick(["search", "read", "known", "blocked"]); detail = r.pick(["سعر الدولار", "  euro\nrate ", "liebherr.com", "‏mascus.com"]);
  }
  for (const line of stepLines(lang, step, detail)) {
    if (!line.trim()) return "empty line";
    if (!noPlaceholder(line)) return `placeholder left: ${line}`;
    if (lang === "ar" && step !== "engines" && step !== "search" && step !== "read" && !hasArabic(line)) return `no Arabic: ${line}`;
    if (lang === "ar" && /[0-9]/.test(line.replace(/[A-Za-z.\-:‏ \n]+[0-9]*/g, "")) && step === "meaning") return `western digits in Arabic: ${line}`;
  }
  return null;
}
const run = (from: number, n: number) => { const bad: string[] = []; for (let s = from; s < from + n; s++) { const e = oneCase(s); if (e) bad.push(`seed ${s}: ${e}`); } return bad; };
describe("R7 lines generator", () => {
  it("10,000 cases", () => { expect(run(1, 10_000).slice(0, 5)).toEqual([]); });
  it("held-out", () => { expect(run(7_100_001, 2_000).slice(0, 5)).toEqual([]); });
  it("2,500 sample", () => { expect(run(50_001, 2_500).slice(0, 5)).toEqual([]); });
  it("every new key exists in both languages with the same placeholders", () => {
    for (const k of Object.keys(STRINGS.en).filter((k) => /^(depth\.|web\.(eng|saved|ago|again|fromSaved|title|by|step\.(round2|merged|meaning|words)))|set\.(saved|meaning|dl|download|pause|retry|yes|cancel)/.test(k))) {
      const ph = (s: string) => (s.match(/\{\w+\}/g) ?? []).sort().join();
      expect(ph(STRINGS.ar[k as keyof typeof STRINGS.en] ?? STRINGS.en[k as keyof typeof STRINGS.en]), k).toBe(ph(STRINGS.en[k as keyof typeof STRINGS.en]));
    }
  });
});
