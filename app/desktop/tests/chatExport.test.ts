// Chat exports on the screen (TR-U8–U10): the tag each voice note shows, the "Transcribe N" count, the ✓ line's
// numbers (they must add up), day and time as the chat wrote them, captions like the Rust side, error messages and
// what a drop opens. Examples first, then a generator: 2,500 HARD cases each run; CX_N=10000 for the full run,
// CX_SEED for a held-out set.
import { describe, expect, it } from "vitest";
import { caption, countParts, cxErr, dayText, dayTime, isChatDrop, tagOfVoice, toSend, type Export, type ExportView, type Voice } from "../src/chatExport";

const env = (globalThis as { process?: { env: Record<string, string | undefined> } }).process?.env ?? {};
const N = Number(env.CX_N ?? 2500);
const SEED = Number(env.CX_SEED ?? 424242);
function rng(seed: number) { let s = seed >>> 0; return () => ((s = (s * 1664525 + 1013904223) >>> 0) / 2 ** 32); }

const V = (o: Partial<Voice>): Voice => ({ n: 0, path: "C:/v.opus", how: "exact", apart: 0, check: "", item: "", ...o });

describe("examples (Ali's mock-up)", () => {
  it("tags", () => {
    expect(tagOfVoice(V({ how: "exact" }))).toBe("exact");
    expect(tagOfVoice(V({ how: "close", apart: 6 }))).toBe("close");
    expect(tagOfVoice(V({ how: "unsure" }))).toBe("unsure");
    expect(tagOfVoice(V({ how: "unsure", check: "right" }))).toBe("right");
    expect(tagOfVoice(V({ how: "unsure", check: "wrong" }))).toBe("wrong");
    expect(tagOfVoice(V({ how: "none", path: null }))).toBe("none");
    expect(tagOfVoice(V({ how: "exact", check: "right" }))).toBe("exact");
  });
  it("W1: every voice note exact", () => {
    const v: ExportView = { id: "c", name: "Site team", kind: "whatsapp", added_ms: 0, messages: 212, people: 4, first: "", last: "", counts: { exact: 38, close: 0, unsure: 0, none: 0, wrong: 0, sent: 0 } };
    expect(countParts(v, 38)).toEqual([["cx.messages", 212], ["cx.people", 4], ["cx.allExact", 38]]);
  });
  it("W2: matched by time, not sure, not found", () => {
    const v: ExportView = { id: "c", name: "Site team", kind: "whatsapp", added_ms: 0, messages: 212, people: 4, first: "", last: "", counts: { exact: 0, close: 29, unsure: 6, none: 3, wrong: 0, sent: 0 } };
    expect(countParts(v, 38)).toEqual([["cx.messages", 212], ["cx.people", 4], ["cx.voices", 38], ["cx.byTime", 29], ["cx.unsureN", 6], ["cx.notFound", 3]]);
  });
  it("days, captions, errors, drops", () => {
    expect(dayTime("2026-12-07T10:02:00")).toEqual({ day: "2026-12-07", time: "10:02" });
    expect(dayTime("bad")).toEqual({ day: "", time: "" });
    expect(dayText("2026-12-07")).toBe("7 Dec 2026");
    expect(caption("whatsapp", "PTT-20261207-WA0001.opus (file attached)\nاسمع ده")).toBe("اسمع ده");
    expect(caption("whatsapp", "<Media omitted>")).toBe("");
    expect(caption("telegram", " listen ")).toBe("listen");
    expect(cxErr("broken_zip")).toBe("cx.err.broken_zip");
    expect(cxErr("too_many_files")).toBe("cx.err.too_big");
    expect(cxErr("no_chat")).toBe("cx.err.no_chat");
    expect(cxErr("start: x")).toBe("cx.err.other");
    expect(isChatDrop(["WhatsApp Chat with Hany.zip"])).toBe(true);
    expect(isChatDrop(["result.JSON"])).toBe(true);
    expect(isChatDrop(["call.m4a"])).toBe(false);
    expect(isChatDrop(["a.zip", "b.zip"])).toBe(false);
  });
});

describe(`generator: ${N} chats`, () => {
  it("tags, counts and the Transcribe button agree with an independent count", () => {
    const r = rng(SEED);
    const pick = <T,>(a: T[]) => a[Math.floor(r() * a.length)];
    const shapes = new Set<string>();
    for (let k = 0; k < N; k++) {
      const voices: Voice[] = [];
      const n = Math.floor(r() * 12);
      for (let i = 0; i < n; i++) {
        const how = pick(["exact", "close", "unsure", "none"]);
        const path = how === "none" || r() < 0.03 ? null : pick(["C:/v.opus", "D:\\Phone\\PTT-20261207-WA0001.opus", " C:/a b/ü.opus"]);
        voices.push(V({ n: i, how, path, check: path ? pick(["", "", "right", "wrong"]) : "", item: path && r() < 0.5 ? `t${i}` : "", apart: Math.floor(r() * 900) }));
      }
      // the same counting as Rust Export::counts (a Wrong one counts as no file; a missing path is "none" on the screen)
      const tags = voices.map(tagOfVoice);
      const c = { exact: 0, close: 0, unsure: 0, none: 0, wrong: 0, sent: 0 };
      for (const [i, v] of voices.entries()) {
        const t = tags[i];
        if (t === "wrong") { c.wrong++; c.none++; continue; }
        if (t === "none") { c.none++; continue; }
        if (v.how === "exact") c.exact++; else if (v.how === "close") c.close++; else c.unsure++; // Rust counts by how the file was found
        if (v.item) c.sent++;
      }
      const view: ExportView = { id: "c", name: "x", kind: "whatsapp", added_ms: 0, messages: Math.floor(r() * 5000), people: Math.floor(r() * 30), first: "", last: "", counts: c };
      const parts = countParts(view, voices.length);
      expect(parts[0]).toEqual(["cx.messages", view.messages]);
      expect(parts[1]).toEqual(["cx.people", view.people]);
      const get = (key: string) => parts.find((p) => p[0] === key)?.[1] ?? 0;
      if (voices.length === 0) expect(parts[2][0]).toBe("cx.noVoices");
      else if (c.exact === voices.length) expect(get("cx.allExact")).toBe(voices.length);
      else expect(get("cx.ownFile") + get("cx.byTime") + get("cx.unsureN") + get("cx.notFound")).toBe(voices.length); // they add up
      expect(parts.every(([key, v]) => key === "cx.noVoices" || key === "cx.messages" || key === "cx.people" || v > 0)).toBe(true);
      const e = { voices } as Export;
      expect(toSend(e)).toBe(voices.filter((v) => v.path && v.how !== "none" && v.check !== "wrong" && !v.item).length);
      for (const [i, v] of voices.entries()) {
        if (!v.path || v.how === "none") expect(tags[i]).toBe("none");
        if (v.check === "wrong" && v.path && v.how !== "none") expect(tags[i]).toBe("wrong");
      }
      shapes.add(`${Math.min(n, 3)}|${tags.includes("wrong")}|${tags.includes("right")}|${c.exact === n}|${c.sent > 0}|${c.none > 0}`);
    }
    expect(shapes.size).toBeGreaterThanOrEqual(N >= 2500 ? 30 : 1);
  });

  it("day and time read the chat's own text (HARD: spaces, marks, Eastern digits are not dates)", () => {
    const r = rng(SEED + 1);
    for (let k = 0; k < N; k++) {
      const y = 2000 + Math.floor(r() * 30), mo = 1 + Math.floor(r() * 12), d = 1 + Math.floor(r() * 28), h = Math.floor(r() * 24), mi = Math.floor(r() * 60);
      const p = (x: number) => String(x).padStart(2, "0");
      const iso = `${y}-${p(mo)}-${p(d)}${r() < 0.5 ? "T" : " "}${p(h)}:${p(mi)}:${p(Math.floor(r() * 60))}`;
      const dt = dayTime(iso);
      expect(dt).toEqual({ day: `${y}-${p(mo)}-${p(d)}`, time: `${p(h)}:${p(mi)}` });
      expect(dayText(dt.day)).toBe(`${d} ${["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"][mo - 1]} ${y}`);
      const bad = pick(r, [` ${iso}`, `\u200f${iso}`, iso.replace(/\d/g, (c) => "٠١٢٣٤٥٦٧٨٩"[Number(c)]), iso.slice(0, 8), ""]);
      expect(dayTime(bad)).toEqual({ day: "", time: "" });
    }
  });
});

function pick<T>(r: () => number, a: T[]): T { return a[Math.floor(r() * a.length)]; }
