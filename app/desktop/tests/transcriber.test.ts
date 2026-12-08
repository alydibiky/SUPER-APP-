// 🎙 Transcriber (Ali's OK 2026-12-07, TR-U4, U5, U7, U11): the screen's helpers (src/transcriber.ts). Ali's
// examples first, then generators: every run 2,500 HARD cases each; TR_N=10000 for the full run, TR_SEED for a
// held-out set (new seeds). The times must be the same as the Rust side's (subtitles, Word, .txt).
import { describe, expect, it } from "vitest";
import { clock, errKey, isArabic, languages, mergeLines, mono, plainText, share, splitLine, tagOf, toCheck, wav16, whenText, PREVIEW_LINES, type Line } from "../src/transcriber";
import trTs from "../src/transcriber.ts?raw";
import heardTsx from "../src/ChatHeard.tsx?raw";
import exportTsx from "../src/ChatExportView.tsx?raw";
import helperPy from "../../sidecar/transcribe/transcribe.py?raw";
import { STRINGS } from "../src/i18n";
import screen from "../src/TranscriberScreen.tsx?raw";
import deskRs from "../src-tauri/src/transcriber_desk.rs?raw";

const env = (globalThis as { process?: { env: Record<string, string | undefined> } }).process?.env ?? {};
const N = Number(env.TR_N ?? 2500);
const SEED = Number(env.TR_SEED ?? 20261207);
function rng(seed: number) { let s = seed >>> 0; return () => ((s = (s * 1664525 + 1013904223) >>> 0) / 2 ** 32); }
const EN = STRINGS.en as Record<string, string>;

/** The Rust stamp() written out again with whole numbers only (the oracle). */
function oracle(s: number): string {
  const ms = Math.round(Math.max(0, Number.isFinite(s) ? s : 0) * 1000);
  const h = Math.trunc(ms / 3_600_000), m = Math.trunc(ms / 60_000) % 60, sec = Math.trunc(ms / 1000) % 60;
  const two = (n: number) => (n < 10 ? "0" : "") + n;
  return h > 0 ? `${h}:${two(m)}:${two(sec)}` : `${m}:${two(sec)}`;
}

describe("Ali's examples (the approved TR page)", () => {
  it("times as the screen, subtitles and Word show them", () => {
    expect([clock(27), clock(2890), clock(59.9996), clock(3725.5), clock(0), clock(-3), clock(NaN)]).toEqual(["0:27", "48:10", "1:00", "1:02:05", "0:00", "0:00", "0:00"]);
    // same cases as the Rust test (tests/transcriber_desk.rs) gives for stamp()
    expect(deskRs).toContain('if srt { format!("{h:02}:{m:02}:{sec:02},{rest:03}") } else if h > 0 { format!("{h}:{m:02}:{sec:02}") } else { format!("{m}:{sec:02}") }');
  });
  it("Weekly meeting: 31 of 48 minutes, 64 %", () => {
    expect(Math.round(share(1850, 2890) * 100)).toBe(64);
    expect(tagOf({ state: "reading", done_s: 1850, seconds: 2890, cut_short: false })).toEqual({ key: "reading", pct: 64 });
    expect(tagOf({ state: "done", done_s: 27, seconds: 27, cut_short: true }).key).toBe("cut");
    expect(tagOf({ state: "odd", done_s: 0, seconds: 0, cut_short: false }).key).toBe("waiting");
  });
  it("Copy gives the same text as the .txt file", () => {
    const t = plainText({ name: "Site call 07-12", lines: PREVIEW_LINES, names: { "Speaker 1": "Hany" } });
    expect(t.split("\n").slice(0, 4)).toEqual(["Site call 07-12", "", "[0:00] Hany: يا باشمهندس الونش الـ 100 طن وصل الموقع الساعة 7 الصبح", "[0:06] Hany: الأرض طرية عند الركن الشمالي، محتاجين ألواح خشب تحت الرجول"]);
    expect(t).toContain("[0:13] Speaker 2: تمام");
    expect(plainText({ name: "x", lines: [{ ...PREVIEW_LINES[0], speaker: "" }], names: {} })).toBe("x\n\n[0:00] يا باشمهندس الونش الـ 100 طن وصل الموقع الساعة 7 الصبح\n");
  });
  it("languages, direction, dates, errors", () => {
    expect(languages(PREVIEW_LINES)).toEqual(["Arabic", "English"]);
    expect([isArabic(PREVIEW_LINES[0].text), isArabic(PREVIEW_LINES[3].text), isArabic("OK تمام"), isArabic("")]).toEqual([true, false, true, false]);
    const now = new Date(2026, 11, 7, 9, 0).getTime();
    expect(whenText(new Date(2026, 11, 7, 7, 41).getTime(), now)).toEqual({ day: "today", date: "7 Dec", time: "07:41" });
    expect(whenText(new Date(2026, 11, 6, 23, 59).getTime(), now).day).toBe("yesterday");
    expect(whenText(new Date(2025, 0, 2, 8, 5).getTime(), now)).toEqual({ day: "date", date: "2 Jan 2025", time: "08:05" });
    expect([errKey("broken"), errKey("engine_no_memory"), errKey("??")]).toEqual(["tr.err.broken", "tr.err.engine", "tr.err.other"]);
  });
  it("every message the screen and the Rust side can show has its English line", () => {
    const keys = new Set([...screen.matchAll(/"(tr\.[a-zA-Z0-9_.]+)"/g)].map((m) => m[1]));
    for (const k of ["done", "cut", "waiting", "reading", "needs_model", "needs_reader", "failed"]) keys.add(`tr.tag.${k}`);
    for (const c of ["broken", "wav_kind_not_read", "no_sound", "not_sound", "slow", "stopped", "helper", "engine_x", "zz"]) keys.add(errKey(c));
    // every error code the Rust side stores on a recording is known (or falls to the general message on purpose)
    for (const m of deskRs.matchAll(/it\.error = "([a-z_]+)"/g)) expect(errKey(m[1])).not.toBe("tr.err.other");
    const missing = [...keys].filter((k) => !EN[k]);
    expect(missing).toEqual([]);
    expect(keys.size).toBeGreaterThan(50);
  });
});

describe(`generators (${N} HARD cases each, seed ${SEED})`, () => {
  it("times: the same as the Rust side for any number", () => {
    const r = rng(SEED), shapes = new Set<string>();
    for (let i = 0; i < N; i++) {
      const k = Math.floor(r() * 8);
      const s = [r() * 60, r() * 3600, r() * 40000, Math.floor(r() * 7200) - 0.0005, Math.floor(r() * 7200) + 0.9995, -r() * 9, [NaN, Infinity, -Infinity, 1e12][i % 4], Math.floor(r() * 100) * 59.99951][k];
      const got = clock(s);
      expect(got, `${s}`).toBe(oracle(s));
      expect(got).toMatch(/^(\d+:\d\d:\d\d|\d{1,2}:\d\d)$/);
      shapes.add(`${k}:${got.split(":").length}:${got.length}`);
    }
    expect(shapes.size).toBeGreaterThan(15);
  });
  it("live lines: none lost, none twice, always in time order", () => {
    const r = rng(SEED + 1), shapes = new Set<string>();
    for (let i = 0; i < N; i++) {
      const n = 1 + Math.floor(r() * 12);
      const all: Line[] = Array.from({ length: n }, (_, j) => ({ start: j * 5 + Math.floor(r() * 2), end: j * 5 + 4, text: `piece ${j}`, sure: r() > 0.2, language: r() > 0.5 ? "Arabic" : "English", speaker: "" }));
      // arrival: shuffled, some twice (a restart sends them again)
      const arrive = [...all, ...all.filter(() => r() < 0.3)].sort(() => r() - 0.5);
      let have: Line[] = [];
      for (const l of arrive) have = mergeLines(have, { ...l });
      expect(have.map((l) => l.text)).toEqual(all.map((l) => l.text));
      shapes.add(`${n}:${arrive.length - n}`);
    }
    expect(shapes.size).toBeGreaterThan(30);
  });
  it("● Record: the WAV is what the Rust side reads, any samples (loud, NaN, ∞, empty)", () => {
    const r = rng(SEED + 2), shapes = new Set<string>();
    for (let i = 0; i < Math.min(N, 3000); i++) {
      const n = Math.floor(r() * 2000) * (i % 50 === 0 ? 0 : 1);
      const kind = Math.floor(r() * 4);
      const x = new Float32Array(n).map(() => [r() * 2 - 1, (r() * 2 - 1) * 4, [NaN, Infinity, -Infinity, 0][Math.floor(r() * 4)], (r() - 0.5) * 1e-4][kind]);
      const rate = [16000, 44100, 48000, 8000][i % 4];
      const b = wav16(x, rate), v = new DataView(b.buffer);
      expect(b.length).toBe(44 + n * 2);
      expect([v.getUint32(4, true), v.getUint32(24, true), v.getUint32(40, true), v.getUint16(22, true), v.getUint16(34, true)]).toEqual([36 + n * 2, rate, n * 2, 1, 16]);
      expect(String.fromCharCode(...b.slice(0, 4), ...b.slice(8, 16), ...b.slice(36, 40))).toBe("RIFFWAVEfmt data");
      for (let j = 0; j < n; j++) {
        const want = Number.isFinite(x[j]) ? Math.max(-1, Math.min(1, x[j])) : 0;
        expect(Math.abs(v.getInt16(44 + j * 2, true) / 32767 - want)).toBeLessThanOrEqual(0.5 / 32767 + 1e-9);
      }
      shapes.add(`${kind}:${rate}:${n === 0}`);
    }
    expect(shapes.size).toBeGreaterThanOrEqual(16);
  });
  it("two channels become one (their average), and share never leaves 0…1", () => {
    const r = rng(SEED + 3);
    for (let i = 0; i < N; i++) {
      const n = 1 + Math.floor(r() * 40);
      const a = new Float32Array(n).map(() => r() * 2 - 1), b = new Float32Array(n + Math.floor(r() * 3)).map(() => r() * 2 - 1);
      const m = mono([a, b]);
      expect(m.length).toBe(n);
      m.forEach((v, j) => expect(Math.abs(v - (a[j] + b[j]) / 2)).toBeLessThan(1e-6));
      const s = share([r() * 100, -5, NaN, Infinity][i % 4], [r() * 100, 0, -1, NaN][Math.floor(i / 4) % 4]);
      expect(s >= 0 && s <= 1 && !Number.isNaN(s)).toBe(true);
    }
  });
});

// ---------- TR-U2/U3: the chat side ----------
import { laterAdd, laterList, laterReady } from "../src/transcriber";
import { apply, busy, newTurn } from "../src/chatText";

function memoryStorage() {
  const m = new Map<string, string>();
  (globalThis as { localStorage?: unknown }).localStorage = { getItem: (k: string) => m.get(k) ?? null, setItem: (k: string, v: string) => void m.set(k, v), removeItem: (k: string) => void m.delete(k) };
  return m;
}

describe("a recording in the chat", () => {
  it("Ali's examples: short → its text then the answer; long → keeps going, the turn ends", () => {
    let tn = newTurn("اكتبلي المكالمة دي وطلعلي المطلوب");
    tn = apply(tn, { kind: "hearing", name: "Site call 07-12", done_s: 9, total_s: 27 });
    expect(busy(tn) && tn.hearing?.done_s === 9).toBe(true);
    tn = apply(tn, { kind: "heard", heard: { id: "p1", name: "Site call 07-12", seconds: 27, lines: PREVIEW_LINES, names: {}, model: "m", cut_short: false } });
    expect([tn.hearing, tn.heard?.length]).toEqual([undefined, 1]);
    tn = apply(tn, { kind: "heard", heard: { id: "p1", name: "Site call 07-12", seconds: 27, lines: PREVIEW_LINES, names: {}, model: "m", cut_short: false } });
    expect(tn.heard?.length).toBe(1);
    let lg = apply(newTurn("لخصلي الاجتماع"), { kind: "hear_later", ids: ["p2"], name: "Weekly meeting", seconds: 2890, text: "لخصلي الاجتماع" });
    expect(busy(lg)).toBe(false);
    lg = apply(newTurn("x"), { kind: "error", code: "speech_model", detail: "" });
    expect(EN["chat.err.speech_model"]).toContain("speech model");
  });
  it("the waiting questions survive a broken storage", () => {
    (globalThis as { localStorage?: unknown }).localStorage = { getItem: () => "{not json", setItem: () => { throw new Error("full"); }, removeItem: () => {} };
    expect(laterList()).toEqual([]);
    expect(() => laterAdd(["a"], "q")).not.toThrow();
    expect(laterReady({ a: "done" })).toEqual([]);
  });
  it(`${N} HARD cases: a question comes back exactly once, only when all its recordings are finished`, () => {
    const r = rng(SEED + 9), shapes = new Set<string>();
    const STATES = ["waiting", "reading", "needs_reader", "needs_model", "done", "failed"];
    for (let i = 0; i < N; i++) {
      memoryStorage();
      const n = 1 + Math.floor(r() * 4);
      const qs = Array.from({ length: n }, (_, k) => ({ ids: Array.from({ length: 1 + Math.floor(r() * 3) }, (_, j) => `t${k}${j}`), text: ["لخصلي الاجتماع", "summarise  it\n", "إيه المطلوب؟ 😀", ""][k % 4] + k }));
      qs.forEach((q) => laterAdd(q.ids, q.text));
      if (r() < 0.2) laterAdd(qs[0].ids, qs[0].text); // the same one twice: kept once
      const states: Record<string, string> = {};
      for (const q of qs) for (const id of q.ids) if (r() > 0.1) states[id] = STATES[Math.floor(r() * STATES.length)]; // missing = removed
      const fin = (id: string) => ["done", "failed", undefined].includes(states[id]);
      const want = qs.filter((q) => q.ids.every(fin)).map((q) => q.text).sort();
      expect(laterReady(states).map((l) => l.text).sort()).toEqual(want);
      expect(laterReady(states)).toEqual([]); // never twice
      expect(laterList().map((l) => l.text).sort()).toEqual(qs.filter((q) => !q.ids.every(fin)).map((q) => q.text).sort());
      shapes.add(`${n}:${want.length}:${Object.keys(states).length % 4}`);
    }
    expect(shapes.size).toBeGreaterThan(20);
  });
});

describe("TR-U6 speaker pack on the screen", () => {
  it("sizes as the ask shows them, and the rows add up", async () => {
    const { mb, tagOf } = await import("../src/transcriber");
    expect(mb(53966322)).toBe("54 MB");
    expect(mb(5993974)).toBe("6.0 MB");
    expect(mb(19691183)).toBe("20 MB");
    expect(mb(999)).toBe("0.0 MB");
    expect(19691183 + 5993974 + 28281165).toBe(53966322);
    expect(tagOf({ state: "naming", done_s: 0, seconds: 10, cut_short: false })).toEqual({ key: "naming" });
  });
  it("Not now is remembered, and broken storage never breaks the screen", async () => {
    const { setSpkNotNow, spkNotNow } = await import("../src/transcriber");
    const m = new Map<string, string>();
    (globalThis as { localStorage?: unknown }).localStorage = { getItem: (k: string) => m.get(k) ?? null, setItem: (k: string, v: string) => void m.set(k, v), removeItem: (k: string) => void m.delete(k) };
    expect(spkNotNow()).toBe(false);
    setSpkNotNow();
    expect(spkNotNow()).toBe(true);
    (globalThis as { localStorage?: unknown }).localStorage = { getItem: () => { throw new Error("off"); }, setItem: () => { throw new Error("full"); }, removeItem: () => {} };
    expect(spkNotNow()).toBe(false);
    expect(() => setSpkNotNow()).not.toThrow();
  });
});

// N-E (Ali's OK 2026-12-08, U1–U6): coloured words and the thin edge, the same on every screen.
describe("N-E: words the model doubted", () => {
  it("Ali's example: one coloured word, the words never changed, 2 lines to check", () => {
    const l = PREVIEW_LINES[2];
    const parts = splitLine(l.text, l.doubt);
    expect(parts.filter((p) => p.doubt).map((p) => p.text)).toEqual(["ومتبدأش"]);
    expect(parts.map((p) => p.text).join("")).toBe(l.text);
    expect(PREVIEW_LINES.filter(toCheck).length).toBe(2); // the English line's edge + the coloured word
    expect(splitLine("a\ufeffb c\x1cd e\u00a0f", [1, 2]).filter((p) => p.doubt).map((p) => p.text)).toEqual(["c\x1cd", "e"]);
    expect(splitLine("", [0])).toEqual([]);
    expect(splitLine("old line")).toEqual([{ text: "old", doubt: false }, { text: " ", doubt: false }, { text: "line", doubt: false }]);
  });
  it("one list of spaces in the helper, Rust and the screen (a word number means the same word everywhere)", () => {
    const py = /^SPACES = "(.*)"$/m.exec(helperPy)?.[1];
    const ts = /const SPACES = "(.*)";/.exec(trTs)?.[1];
    const norm = (x?: string) => (x ?? "").replace(/\\x0b/g, "\\v").replace(/\\x0c/g, "\\f").replace(/\\x85/g, "\\u0085").replace(/\\xa0/g, "\\u00a0");
    expect(norm(py)).toBe(norm(ts));
    expect(norm(ts)).toBe("\\t\\n\\v\\f\\r \\u0085\\u00a0\\u1680\\u2000-\\u200a\\u2028\\u2029\\u202f\\u205f\\u3000");
    expect(deskRs).toContain("split_whitespace()"); // Rust's own list is Unicode's White_Space: the same 25 marks
  });
  it("every screen that shows a transcript uses the one shared line (U6); no old \"not sure\" tag (U3)", () => {
    for (const src of [screen, heardTsx, exportTsx]) {
      expect(src).toContain("<LineText ");
      expect(src).not.toContain("tr.notSure");
      expect(src).not.toContain("trflag-line");
    }
    expect(EN["tr.unsureN"]).toBe("{n} to check");
    expect(EN["tr.notSure"]).toBeUndefined();
  });
  it(`${N} HARD lines: exactly the doubted words are coloured, the text is kept letter for letter`, () => {
    const r = rng(SEED + 9), shapes = new Set<string>();
    const pick = <T,>(a: T[]) => a[Math.floor(r() * a.length)];
    const BANK = ["يا", "هاني", "الونش", "١٢٠", "طن", "ومتبدأش", "OK", "photos", "1.2", "×", "،", "😀", "\u200fتمام", "a\ufeffb", "c\x1cd", "x\u200by", "it's"];
    const SEPS = [" ", " ", "  ", "\n", "\u00a0", "\u0085", "\u3000", "\u2009", "\t", " \n "];
    for (let k = 0; k < N; k++) {
      const n = Math.floor(r() * 25);
      const words = Array.from({ length: n }, () => pick(BANK));
      const seps = words.map(() => pick(SEPS));
      const text = words.map((w, i) => (i ? seps[i] : "") + w).join("");
      const doubt = r() < 0.2 ? undefined : Array.from({ length: Math.floor(r() * 6) }, () => Math.floor(r() * (n + 3)) - (r() < 0.05 ? 1 : 0));
      const parts = splitLine(text, doubt);
      expect(parts.map((p) => p.text).join("")).toBe(text);
      const want = words.filter((_, i) => (doubt ?? []).includes(i));
      expect(parts.filter((p) => p.doubt).map((p) => p.text)).toEqual(want);
      expect(parts.filter((p) => !/^[\t\n\v\f\r \u0085\u00a0\u1680\u2000-\u200a\u2028\u2029\u202f\u205f\u3000]+$/.test(p.text)).length).toBe(n);
      const line: Line = { start: 0, end: 1, text, sure: r() < 0.8, language: "", speaker: "", doubt };
      expect(toCheck(line)).toBe(!line.sure || (doubt?.length ?? 0) > 0);
      shapes.add(`${n}:${want.length}:${doubt === undefined}:${seps.slice(1).map((x) => SEPS.indexOf(x)).sort().join("")}`);
    }
    expect(shapes.size / N).toBeGreaterThan(0.6);
  });
});
