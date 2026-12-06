// The chat's state and lines: 10,000 random event sequences (+ held-out + 2,500 sample). The answer
// must be exactly the words in order; meta lines must name the model and give exact seconds.
import { describe, expect, it } from "vitest";
import type { ChatEvent } from "../src/chat";
import { apply, askLine, busy, errorLine, fromSaved, rowTitle, loadingLine, metaLine, newTurn, routeLine, secs, shownAnswer } from "../src/chatText";
import type { Lang } from "../src/i18n";

function rng(seed: number) {
  let a = seed >>> 0;
  const next = () => { a = (a + 0x6d2b79f5) >>> 0; let t = a; t = Math.imul(t ^ (t >>> 15), t | 1); t ^= t + Math.imul(t ^ (t >>> 7), t | 61); return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };
  return { next, int: (lo: number, hi: number) => lo + Math.floor(next() * (hi - lo + 1)), pick: <T,>(xs: readonly T[]) => xs[Math.floor(next() * xs.length)] };
}
const WORDS = ["Hi", " there", "مرحبا", " يا علي", "\n", "😀", " 100", " طن", "{n}", " كده", "", "Qwen3.8"];
const NAMES: Record<string, string> = { brain: "Qwen3.8-Flash-Next GSQ-RCO IQ3_S + vision", jais: "Jais-3-MoVA-36B-A4B Q4_K_M" };
const CODES = ["engine_not_ready", "busy", "empty", "nothing_downloaded", "nothing_fits", "manual_too_big", "load", "engine", "in_stream", "brand_new"];

function check(seed: number): string[] {
  const r = rng(seed);
  const lang: Lang = r.next() < 0.5 ? "en" : "ar";
  const model = r.pick(["brain", "jais", "unknown-id"]);
  const evs: ChatEvent[] = [{ kind: "plan", job: r.pick(["General", "EgyptianArabic", "Coding", "Weird"]), sure: r.next() < 0.5, model, why: r.pick(["best", "fallback", "manual"]), unload: r.next() < 0.3 ? ["brain"] : [] }];
  if (r.next() < 0.5) evs.push({ kind: "loading", model });
  let want = "";
  for (let i = r.int(0, 30); i > 0; i--) {
    if (r.next() < 0.1) evs.push({ kind: "thinking", text: "hmm" });
    const w = r.pick(WORDS); want += w; evs.push({ kind: "token", text: w });
  }
  const end = r.next();
  const first = r.next() < 0.8 ? r.int(0, 90_000) : null;
  const load = r.pick([0, r.int(1, 60_000)]);
  if (end < 0.8) evs.push({ kind: "done", model, finish: r.pick(["stop", "length", "stopped_by_you", "cut_off"]), first_ms: first, total_ms: r.int(0, 200_000), load_ms: load });
  else evs.push({ kind: "error", code: r.pick(CODES), detail: "x" });
  let turn = newTurn("سؤال");
  const out: string[] = [];
  for (const e of evs) {
    turn = apply(turn, e);
    if (e.kind === "loading" && !loadingLine(lang, turn, NAMES)) out.push("empty loading line");
  }
  if (turn.answer !== want) out.push(`answer ${JSON.stringify(turn.answer)} != ${JSON.stringify(want)}`);
  if (busy(turn)) out.push("still busy after the end");
  if (turn.user !== "سؤال") out.push("user words changed");
  const meta = metaLine(lang, turn, NAMES);
  if (/undefined|NaN|null/.test(meta) || /\{(job|model|s)\}/.test(meta)) out.push("broken meta: " + meta);
  if (!meta.includes(NAMES[model] ?? model)) out.push("meta lacks model: " + meta);
  if (turn.done?.first_ms != null) {
    const s = secs(turn.done.first_ms);
    const shown = lang === "ar" ? s.replace(/[0-9]/g, (d) => "٠١٢٣٤٥٦٧٨٩"[Number(d)]).replace(".", "٫") : s;
    if (!meta.includes(shown)) out.push(`meta lacks ${shown}: ${meta}`);
  }
  if (turn.error && /undefined|\{/.test(errorLine(lang, turn.error.code))) out.push("broken error line");
  // Saved and reopened (built the way chat.rs `record` saves it): the screen must show exactly the same.
  if (turn.done) {
    const back = fromSaved({ user: turn.user, answer: turn.answer, thinking: turn.thinking, job: turn.job ?? "", model: turn.model ?? "", why: turn.why ?? "",
      finish: turn.done.finish, first_ms: turn.done.first_ms, total_ms: turn.done.total_ms, load_ms: turn.done.load_ms, ask: turn.ask ? [turn.ask.code, turn.ask.detail] : null });
    if (metaLine(lang, back, NAMES) !== meta) out.push(`reopened meta differs: ${metaLine(lang, back, NAMES)} != ${meta}`);
    if (shownAnswer(lang, back) !== shownAnswer(lang, turn) || back.thinking !== turn.thinking || back.user !== turn.user) out.push("reopened answer differs");
  }
  return out.map((x) => `seed ${seed} ${lang}: ${x}`);
}
const run = (from: number, n: number) => { const f: string[] = []; for (let s = from; s < from + n && f.length < 5; s++) f.push(...check(s)); return f; };

describe("chat turns: generator", () => {
  it("10,000 random answers", () => expect(run(1, 10_000)).toEqual([]));
  it("held-out 10,000", () => expect(run(5_000_001, 10_000)).toEqual([]));
  it("2,500 sample", () => expect(run(777, 2_500)).toEqual([]));
});

describe("exact rules", () => {
  it("seconds: one decimal, rounded", () => {
    expect([0, 49, 50, 245, 1250, 59_999, -5, NaN].map(secs)).toEqual(["0.0", "0.0", "0.1", "0.2", "1.3", "60.0", "0", "0"]);
  });
  it("a stopped answer says so; an unknown error still reads well", () => {
    let tn = apply(newTurn("x"), { kind: "plan", job: "General", sure: true, model: "brain", why: "manual", unload: [] });
    tn = apply(tn, { kind: "done", model: "brain", finish: "stopped_by_you", first_ms: 245, total_ms: 300, load_ms: 420 });
    expect(metaLine("en", tn, NAMES)).toBe("Everyday questions (the Brain) · Qwen3.8-Flash-Next GSQ-RCO IQ3_S + vision · your pick · first word in 0.2 s · stopped by you");
    // R-U1 (2026-12-06): the load time moved to the line before the answer, said once
    expect(routeLine("en", tn, NAMES)).toContain("loaded in 0.4 s");
    expect(metaLine("ar", tn, NAMES)).toContain("Qwen3.8-Flash-Next");
    expect(errorLine("en", "brand_new")).toBe("The engine stopped answering. It repairs itself; try again.");
  });
});

describe("calculator answers", () => {
  it("say they were computed by code, and keep the value exact", () => {
    let tn = apply(newTurn("احسب ١٥٠٠٠ × ١٫١٤"), { kind: "plan", job: "Tool", sure: true, model: "calculator", why: "tool_exact", unload: [] });
    tn = apply(tn, { kind: "token", text: "17100.5" });
    tn = apply(tn, { kind: "done", model: "calculator", finish: "stop", first_ms: 3, total_ms: 3, load_ms: 0 });
    expect(metaLine("en", tn, {})).toBe("Calculator · computed exactly by code · first word in 0.0 s");
    expect(shownAnswer("ar", tn)).toBe("١٧١٠٠٫٥");
    expect(shownAnswer("en", tn)).toBe("17100.5");
    expect(tn.answer).toBe("17100.5");
  });
  it("ask instead of guessing", () => {
    const tn = apply(newTurn("5 tons"), { kind: "ask", code: "ambiguous_ton", detail: "tonne (1000 kg) / short ton (907.18474 kg)" });
    expect(tn.ask?.code).toBe("ambiguous_ton");
    expect(busy(tn)).toBe(true); // done arrives next
  });
});

describe("calendar answers", () => {
  it("say the calendar computed it, in both languages", () => {
    let tn = apply(newTurn("كام يوم شغل بين ٦/١٢/٢٠٢٦ و ١٠/١٢/٢٠٢٦"), { kind: "plan", job: "Tool", sure: true, model: "calendar", why: "tool_date", unload: [] });
    tn = apply(tn, { kind: "token", text: "5 يوم شغل من 2026-12-06 لـ 2026-12-10" });
    tn = apply(tn, { kind: "done", model: "calendar", finish: "stop", first_ms: 1, total_ms: 1, load_ms: 0 });
    expect(metaLine("en", tn, {})).toBe("Calendar · computed exactly by code (weekend Friday + Saturday) · first word in 0.0 s");
    expect(metaLine("ar", tn, {})).toContain("التقويم");
    expect(shownAnswer("ar", tn)).toBe("٥ يوم شغل من ٢٠٢٦-١٢-٠٦ لـ ٢٠٢٦-١٢-١٠");
  });
  it("explain a date it cannot be sure of, keeping what Ali wrote", () => {
    expect(askLine("en", "two_digit_year", "3/12/26")).toBe("“3/12/26” has a 2-digit year, so the century isn't clear. Write the full year, like 2026.");
    expect(askLine("ar", "impossible_date", "31/2/2026")).toContain("31/2/2026");
    expect(askLine("en", "ambiguous_ton", "x")).toContain("more than one thing");
  });
});

describe("saved chats", () => {
  it("come back on screen exactly as they were", () => {
    const s = { user: "احسب ١٥٠٠٠ × ١٫١٤\n  ‏لو سمحت", answer: "17100", thinking: "", job: "Tool", model: "calculator", why: "tool_exact", finish: "stop", first_ms: 2, total_ms: 2, load_ms: 0, ask: null };
    const tn = fromSaved(s);
    expect(tn.user).toBe(s.user); // Ali's own words, untouched
    expect(busy(tn)).toBe(false);
    expect(metaLine("en", tn, {})).toBe("Calculator · computed exactly by code · first word in 0.0 s");
    expect(shownAnswer("ar", tn)).toBe("١٧١٠٠");
    const asked = fromSaved({ ...s, answer: "", ask: ["two_digit_year", "3/12/26"], model: "calendar", why: "tool_ask" });
    expect(asked.ask).toEqual({ code: "two_digit_year", detail: "3/12/26" });
    const stopped = fromSaved({ ...s, model: "brain", job: "General", why: "best", finish: "stopped_by_you", load_ms: 400 });
    expect(metaLine("en", stopped, { brain: "Brain" })).toContain("stopped by you");
  });
  it("show a title even if one is empty", () => {
    expect(rowTitle("en", { id: "c1", title: "  ", updated_ms: 0, turns: 1 })).toBe("New chat");
    expect(rowTitle("ar", { id: "c1", title: "ونش ٥٠ طن", updated_ms: 0, turns: 1 })).toBe("ونش ٥٠ طن");
  });
});

describe("today's date", () => {
  it("is the laptop's own local date, zero-padded", async () => {
    const { today } = await import("../src/chat");
    expect(today(new Date(2026, 11, 4, 23, 59))).toBe("2026-12-04"); // late at night stays the same day
    expect(today(new Date(2027, 0, 1, 0, 0))).toBe("2027-01-01");
  });
});
