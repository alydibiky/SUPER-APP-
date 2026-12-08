// Phone app screens (Ali's U5–U7, 2026-12-08): the helpers in src/mobile.ts. Ali's numbers first (3.1 + 84.2 + 9.6
// = 96.9 MB), then generators: MB_N (default 2,500; 10,000 for the full run), MB_SEED for a held-out set.
import { describe, expect, it } from "vitest";
import { phoneBarKey } from "../src/phone";
import { keptMb, lineKey, mScan, pairWhyKey, toBase64, voiceStep, mLibs, mKeep, mAsk, mChat, PREVIEW_CHATS_MB, type MLib, type MVoice } from "../src/mobile";
import { STRINGS } from "../src/i18n";
import screen from "../src/MobileApp.tsx?raw";

const env = (globalThis as { process?: { env: Record<string, string | undefined> } }).process?.env ?? {};
const N = Number(env.MB_N ?? 2500);
const SEED = Number(env.MB_SEED ?? 20261208);
function rng(seed: number) { let s = seed >>> 0; return () => ((s = (s * 1664525 + 1013904223) >>> 0) / 2 ** 32); }
const EN = STRINGS.en as Record<string, string>;

describe("phone app", () => {
  it("Ali's numbers: 3.1 + 84.2 + 9.6 = 96.9 MB; unticking a library takes it off", async () => {
    const libs = await mLibs();
    expect(keptMb(PREVIEW_CHATS_MB, libs)).toBe(96.9);
    expect(keptMb(PREVIEW_CHATS_MB, await mKeep("L2", false))).toBe(87.3);
    await mKeep("L2", true);
  });
  it("every status line and voice state has its English words", () => {
    for (const s of ["connected", "wifi", "tunnel", "none", "unpaired"] as const) expect(EN[lineKey(s)]).toBeTruthy();
    for (const s of ["waiting", "sent", "reading", "done", "failed"] as const) expect(EN[voiceStep({ state: s } as MVoice)]).toBeTruthy();
    for (const k of (screen.match(/"mb\.[a-zA-Z]+"/g) ?? [])) expect(EN[k.slice(1, -1)], k).toBeTruthy();
  });
  it("a question shows at once in its chat, waiting; an empty one is not sent", async () => {
    expect(await mAsk("   ", null)).toBe(null);
    const id = await mAsk("كام طن على 14 متر؟", "c1");
    expect(id).toBe("c1");
    const t = await mChat("c1");
    expect(t[t.length - 1]).toEqual({ who: "you", text: "كام طن على 14 متر؟", waiting: true });
  });
  it(`${N} random libraries: the MB total adds up to the tenth`, () => {
    const r = rng(SEED);
    let wrong = 0;
    for (let k = 0; k < N; k++) {
      const libs: MLib[] = Array.from({ length: Math.floor(r() * 8) }, (_, i) => ({ id: `L${i}`, name: "x", kept: r() < 0.6, have: 0, total: 0, mb: Math.round(r() * 20000) / 10 }));
      const chats = Math.round(r() * 500) / 10;
      const want = [chats, ...libs.filter((l) => l.kept).map((l) => l.mb)].reduce((a, b) => a + Math.round(b * 10), 0) / 10;
      const got = keptMb(chats, libs);
      if (got !== want || Math.round(got * 10) !== got * 10 || String(got).split(".")[1]?.length > 1) wrong++;
    }
    expect(wrong).toBe(0);
  });
  it(`${N} random voice notes: base64 gives back every byte (long ones too)`, () => {
    const r = rng(SEED + 1);
    let wrong = 0;
    for (let k = 0; k < N; k++) {
      const n = k % 50 === 0 ? 70_000 + Math.floor(r() * 40_000) : Math.floor(r() * 3000);
      const b = new Uint8Array(n);
      for (let i = 0; i < n; i++) b[i] = Math.floor(r() * 256);
      const back = Uint8Array.from(atob(toBase64(b)), (c) => c.charCodeAt(0));
      if (back.length !== n || back.some((x, i) => x !== b[i])) wrong++;
    }
    expect(wrong).toBe(0);
  });
});

import { mmss } from "../src/phone";
describe("voice note length", () => {
  it("m:ss never shows 60 seconds or 0:00 for almost a minute", () => {
    expect([mmss(0), mmss(59.4), mmss(59.6), mmss(61), mmss(3599.5), mmss(-3), mmss(NaN)]).toEqual(["0:00", "0:59", "1:00", "1:01", "60:00", "0:00", "0:00"]);
    for (let s = 0; s < 10000; s += 0.37) { const [m, ss] = mmss(s).split(":").map(Number); expect(m * 60 + ss).toBe(Math.round(s)); expect(ss).toBeLessThan(60); }
  });
});

describe("pairing by QR (U1)", () => {
  it("each failure shows a line that exists, in the right words", () => {
    for (const w of ["scan_first", "not_a_code", "camera", "refused", "timeout", "", "x"]) {
      const k = pairWhyKey(w);
      expect(EN[k], w).toBeTruthy();
    }
    expect(pairWhyKey("scan_first")).toBe("mb.scan_first");
    expect(pairWhyKey("not_a_code")).toBe("mb.not_a_code");
    expect(pairWhyKey("camera")).toBe("mb.camera");
    expect(pairWhyKey("busy")).toBe("mb.pairFail");
  });
  it("the preview scan gives a code the pairing reads as a QR", async () => {
    expect(await mScan()).toMatch(/^SUPERAPP1-[0-9a-f]{64}-[0-9a-f]{64}$/);
  });
});

describe("laptop status bar: Phone: Wi-Fi / tunnel (U4)", () => {
  // the expected answer is worked out here from the rule written out, never from phoneBarKey
  const run = (seed: number) => {
    let s = seed >>> 0;  // mulberry32: an even spread (a plain LCG's low bits repeat, so few cases showed a phone)
    const rnd = (k: number) => { s = (s + 0x6d2b79f5) >>> 0; let x = Math.imul(s ^ (s >>> 15), 1 | s); x ^= x + Math.imul(x ^ (x >>> 7), 61 | x); return ((x ^ (x >>> 14)) >>> 0) % k; };
    const now = 1_800_000_000_000;
    let wrong = 0, shown = 0;
    for (let i = 0; i < 10_000; i++) {
      const on = rnd(5) !== 0;
      const devices = Array.from({ length: rnd(4) }, (_, j) => ({
        id: String(j), name: "p", paired_ms: 0,
        seen_ms: now - [0, 30_000, 149_000, 151_000, 3_600_000, -2_000, -60_000][rnd(7)],
        way: ["wifi", "tunnel", "", undefined, "WIFI"][rnd(5)],
      }));
      let best: (typeof devices)[number] | null = null;
      for (const d of devices) {
        const age = now - d.seen_ms;
        if ((d.way === "wifi" || d.way === "tunnel") && age <= 150_000 && age >= -5_000 && (!best || d.seen_ms > best.seen_ms)) best = d;
      }
      const want = !on || !best ? null : best.way === "wifi" ? "phone.barWifi" : "phone.barTunnel";
      if (want) shown++;
      if (phoneBarKey({ on, devices }, now) !== want) wrong++;
    }
    return { wrong, shown };
  };
  it("10,000 random device lists", () => {
    const r = run(20261208);
    expect(r.wrong).toBe(0);
    expect(r.shown).toBeGreaterThan(2_000);
  });
  it("held-out: 10,000 more from a new seed", () => expect(run(777_777).wrong).toBe(0));
  it("its lines exist", () => {
    expect(EN["phone.barWifi"]).toBe("Phone: Wi-Fi");
    expect(EN["phone.barTunnel"]).toBe("Phone: tunnel");
  });
});
