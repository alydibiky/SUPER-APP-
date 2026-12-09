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

import { arrivedActions } from "../src/phone";
import { batches, noteLine, outStep, tenths, wifiTenths, mOuts, mSendAll, type MOut } from "../src/mobile";
describe("phone photos and files (PF1–PF9)", () => {
  const rng = (seed: number) => {
    let s = seed >>> 0;
    return (k: number) => { s = (s + 0x6d2b79f5) >>> 0; let x = Math.imul(s ^ (s >>> 15), 1 | s); x ^= x + Math.imul(x ^ (x >>> 7), 61 | x); return ((x ^ (x >>> 14)) >>> 0) % k; };
  };
  // each day: random batches and files in random states; the expected numbers are worked out here from the rules
  // written out (tenths of a MB per item, then added), never from batches()
  const run = (seed: number) => {
    const rnd = rng(seed);
    let wrong = 0;
    const shapes = new Set<string>();
    for (let day = 0; day < 10_000; day++) {
      const outs: MOut[] = [];
      const want = new Map<string, { n: number; done: number; failed: number; sentT: number; fullT: number; wifiT: number; note: string }>();
      let wifiAll = 0, shape = "";
      for (let b = 0; b < 1 + rnd(3); b++) {
        const n = 1 + rnd(6);
        const w = { n, done: 0, failed: 0, sentT: 0, fullT: 0, wifiT: 0, note: "" };
        for (let i = 1; i <= n; i++) {
          const bytes = [1, 999_999, 2_349_999, 2_350_000, 14_400_000, 22 * 1024 * 1024][rnd(6)] + rnd(1000);
          const small = rnd(3) ? Math.floor(bytes / (2 + rnd(5))) : 0;
          const state = (["waiting", "sent", "done", "failed"] as const)[rnd(4)];
          const small_sent = small > 0 && state !== "waiting" && rnd(2) === 0;
          const waits_wifi = state !== "done" && state !== "failed" && rnd(2) === 0;
          const note = rnd(4) === 0 ? ["report:x.pdf", "library:Sites", "saved:2026-12-08 GC", "no_picture_model"][rnd(4)] : "";
          outs.push({ id: `${b}-${i}`, kind: "photo", name: "p.jpg", bytes, small_bytes: small, small_sent, state, error: "", note, site: "S", batch: `b${b}`, choice: "report", n, i, made_ms: b, waits_wifi });
          const t10 = Math.round(bytes / 100_000);
          w.fullT += t10;
          if (state === "done") { w.done++; w.sentT += t10; } else if (small_sent) w.sentT += Math.round(small / 100_000);
          if (state === "failed") w.failed++;
          if (waits_wifi) { w.wifiT += t10; wifiAll += t10; }
          if (note) w.note = note;
          shape += state[0] + (small_sent ? "s" : "") + (waits_wifi ? "w" : "");
        }
        want.set(`b${b}`, w);
        shape += "|";
      }
      for (let f = 0; f < rnd(3); f++) {
        const bytes = 1 + rnd(9_000_000), waits_wifi = rnd(2) === 0;
        outs.push({ id: `f${f}`, kind: "file", name: "x.pdf", bytes, small_bytes: 0, small_sent: false, state: waits_wifi ? "waiting" : "done", error: "", note: "", site: "", batch: "", choice: "", n: 0, i: 0, made_ms: 9, waits_wifi });
        if (waits_wifi) wifiAll += Math.round(bytes / 100_000);
        shape += waits_wifi ? "F" : "f";
      }
      shapes.add(shape);
      const rows = batches(outs);
      let ok = rows.length === want.size && wifiTenths(outs) === wifiAll;
      for (const r of rows) {
        const w = want.get(r.batch)!;
        ok &&= !!w && r.n === w.n && r.done === w.done && r.failed === w.failed && r.sentT === w.sentT && r.fullT === w.fullT && r.wifiT === w.wifiT && r.note === w.note;
        // what is shown adds up: the batch's total is the sum of its photos as each is shown (tenths)
        ok &&= r.fullT === outs.filter((o) => o.batch === r.batch).reduce((a, o) => a + tenths(o.bytes), 0);
      }
      for (const o of outs) {
        const k = outStep(o);
        const exp = o.state === "failed" ? "mb.oFailed" : o.state === "done" ? "mb.vDone" : o.waits_wifi ? (o.small_sent ? "mb.oSmallSent" : "mb.oWifi") : o.state === "sent" ? "mb.vSent" : "mb.vWaiting";
        ok &&= k === exp && !!EN[k];
      }
      if (!ok) wrong++;
    }
    return { wrong, shapes: shapes.size / 10_000 };
  };
  it("10,000 random waiting lists: every number adds up, every tag is right", () => {
    const r = run(20261208);
    expect(r.wrong).toBe(0);
    expect(r.shapes).toBeGreaterThan(0.6);
  });
  it("held-out: 10,000 more from a new seed", () => expect(run(424_242).wrong).toBe(0));

  it("Ali's numbers: 6 photos 14.4 MB, smaller 3.1 MB; Send all now = 14.4 + 8.4 = 22.8 MB", async () => {
    const o = await mOuts();
    const [b] = batches(o.outs);
    expect([b.n, b.fullT, b.sentT, b.wifiT]).toEqual([6, 144, 31, 144]);
    expect(wifiTenths(o.outs)).toBe(228);
    expect(EN["mb.sendAll"].replace("{mb}", "22.8")).toBe("Send all now on 4G (22.8 MB)");
    const after = await mSendAll();
    expect(wifiTenths(after.outs)).toBe(0);
  });

  it("every note the laptop sends has its line, with the file name kept", () => {
    const cases: [string, string | null, string][] = [
      ["report:2026-12-08 GC-15 report.pdf", "mb.nReport", "2026-12-08 GC-15 report.pdf"],
      ["report:a:b.pdf", "mb.nReport", "a:b.pdf"],
      ["library:Sites", "mb.nLibrary", "Sites"],
      ["report:x.pdf|library_failed", "mb.nLibraryFailed", "x.pdf"],
      ["saved:2026-12-08 موقع ٦ أكتوبر", "mb.nSaved", "2026-12-08 موقع ٦ أكتوبر"],
      ["no_picture_model", "mb.nNoModel", ""],
      ["report_failed:pdf_engine", "mb.nReportFailed", ""],
      ["", null, ""],
    ];
    for (const [n, key, f] of cases) {
      const r = noteLine(n);
      expect(r?.key ?? null).toBe(key);
      if (r) { expect(r.f).toBe(f); expect(EN[r.key]).toBeTruthy(); }
    }
  });

  it("10,000 random arrived files: Open is never offered for a file that can run a program", () => {
    const rnd = rng(99);
    const runs = ["exe", "EXE", "bat", "cmd", "msi", "ps1", "vbs", "js", "lnk", "scr", "reg", "hta", "jar", "url", "iso"];
    const safe = ["pdf", "PDF", "docx", "txt", "md", "jpg", "xlsx", "png", "opus"];
    let wrong = 0;
    for (let i = 0; i < 10_000; i++) {
      const bad = rnd(2) === 0;
      const ext = bad ? runs[rnd(runs.length)] : safe[rnd(safe.length)];
      const trick = ["", ".pdf", " (2)", ".jpg "][rnd(4)];
      const name = `Invoice${trick}.${ext}${["", ".", " ", ". "][rnd(4)]}`;
      const kind = rnd(4) === 0 ? "photos" : "file";
      const path = `C:\\Users\\Ali\\Documents\\Super App\\Phone\\Files\\${name}`;
      const a = arrivedActions({ id: "x", name, state: "done", added_ms: 0, seconds: 0, kind, path });
      const book = ["pdf", "docx", "txt", "md"].includes(ext.toLowerCase());
      const expOpen = kind === "photos" ? ext.toLowerCase() === "pdf" : !bad;
      if (a.open !== expOpen || !a.folder || a.library !== book) wrong++;
    }
    expect(wrong).toBe(0);
    expect(arrivedActions({ id: "v", name: "v", state: "done", added_ms: 0, seconds: 0, kind: "voice" }).open).toBe(false);
  });

  it("the phone screen has the Photos and Files tiles, the 4 choices and Send all now", () => {
    for (const id of ["mb-tile-photos", "mb-tile-files", "mb-site", "mb-sendall", "mb-backs", "mb-choice-${c}"]) expect(screen).toContain(id);
    for (const k of ["mb.c.ask", "mb.c.report", "mb.c.library", "mb.c.save", "mb.needsModel", "mb.oWifi", "mb.oSmallSent"] as const) expect(EN[k]).toBeTruthy();
  });
});
