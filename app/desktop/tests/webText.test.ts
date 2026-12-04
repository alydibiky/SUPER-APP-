// Web search on screen (docs/WEB_SEARCH.md): 10,000 random turns with web events (+ held-out + 2,500
// sample). Checks: the card waits for Ali (not "busy"), the searched words are kept exactly, the
// sources are the last ones sent, a failed search ALWAYS says "may be old" (code, not the model), and
// every line exists in English and Arabic for every reason, private kind and failure.
import { describe, expect, it } from "vitest";
import { clock, setWebKey, getWebSettings, setWebAuto, type ChatEvent, type Source } from "../src/chat";
import { apply, busy, errorLine, fromSaved, hostOf, metaLine, newTurn, privateLine, sourceLine, timeOf, webFailedLine, webWhy } from "../src/chatText";
import { STRINGS, t, type Lang } from "../src/i18n";

function rng(seed: number) {
  let a = seed >>> 0;
  const next = () => { a = (a + 0x6d2b79f5) >>> 0; let t = a; t = Math.imul(t ^ (t >>> 15), t | 1); t ^= t + Math.imul(t ^ (t >>> 7), t | 61); return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };
  return { next, int: (lo: number, hi: number) => lo + Math.floor(next() * (hi - lo + 1)), pick: <T,>(xs: readonly T[]) => xs[Math.floor(next() * xs.length)] };
}
const REASONS = ["asked", "link", "rate", "price_now", "news", "weather", "results", "latest", "chosen"];
const KINDS = ["name", "money", "phone", "email", "national_id"];
const FAILS = ["offline", "bad_key", "limit", "no_key", "service"];
const QUERIES = ["سعر الدولار النهارده كام؟", "  euro  rate\ntoday ", "‏الجو بكره", "latest Liebherr 😀", "سعر ١٬٢٥٠٬٠٠٠"];
const OLD = { en: STRINGS.en["web.old"], ar: STRINGS.ar["web.old"] };

function src(r: ReturnType<typeof rng>, n: number): Source[] {
  return Array.from({ length: n }, (_, i) => ({ title: r.pick(["NBE", "البنك الأهلي", "CBE 😀", ""]), url: r.pick([`https://www.bank${i}.example/rates?a=1&b=2`, `http://x${i}.eg`, "not a url"]), opened: r.next() < 0.5 }));
}

function check(seed: number): string[] {
  const r = rng(seed);
  const lang: Lang = r.next() < 0.5 ? "en" : "ar";
  const shape = r.int(0, 3); // 0 ask card, 1 searched + answer, 2 search failed + answer, 3 searched then stopped
  const q = r.pick(QUERIES);
  const bad: string[] = [];
  let turn = newTurn(q);
  const evs: ChatEvent[] = [];
  let wantSources: Source[] | undefined;
  if (shape === 0) {
    const kinds = r.next() < 0.5 ? [] : Array.from({ length: r.int(1, 3) }, () => r.pick(KINDS));
    evs.push({ kind: "web_ask", reason: r.pick(REASONS), query: q, clean: kinds.length ? "clean words" : null, private: kinds, no_key: r.next() < 0.3 });
  } else {
    evs.push({ kind: "searching", query: q, reason: r.pick(REASONS) });
    if (shape === 2) evs.push({ kind: "web_failed", code: r.pick(FAILS) });
    if (shape === 1) { wantSources = src(r, r.int(0, 8)); evs.push({ kind: "sources", query: q, at: clock(new Date(2026, 11, 4, r.int(0, 23), r.int(0, 59))), sources: wantSources }); }
    if (shape === 3) evs.push({ kind: "error", code: "stopped", detail: "" });
    else {
      evs.push({ kind: "plan", job: "General", sure: true, model: "brain", why: "best", unload: [] });
      for (let i = r.int(1, 5); i > 0; i--) evs.push({ kind: "token", text: r.pick(["48.50 ", "[1] ", "مش متأكد "]) });
      evs.push({ kind: "done", model: "brain", finish: "stop", first_ms: r.int(0, 9000), total_ms: 9000, load_ms: 0 });
    }
  }
  evs.forEach((e, i) => {
    turn = apply(turn, e);
    if (i < evs.length - 1 && shape !== 0 && !busy(turn)) bad.push(`seed ${seed}: not busy in the middle after ${e.kind}`);
  });
  if (busy(turn)) bad.push(`seed ${seed}: still busy at the end (shape ${shape})`);
  if (turn.user !== q) bad.push(`seed ${seed}: Ali's words changed`);
  if (shape === 0 && !turn.webAsk) bad.push(`seed ${seed}: card lost`);
  if (shape > 0 && turn.web?.query !== q) bad.push(`seed ${seed}: searched words changed: ${JSON.stringify(turn.web?.query)}`);
  if (shape === 1 && turn.web?.sources !== wantSources) bad.push(`seed ${seed}: sources not the ones sent`);
  const meta = metaLine(lang, turn, {});
  if (shape === 2 && !meta.includes(OLD[lang])) bad.push(`seed ${seed}: failed search not marked old: ${meta}`);
  if (shape === 1 && meta.includes(OLD[lang])) bad.push(`seed ${seed}: good search marked old`);
  if (shape === 1) {
    const n = wantSources!.filter((s) => s.opened).length;
    if (!meta.includes(t(lang, "web.meta", { n }))) bad.push(`seed ${seed}: pages read count wrong: ${meta}`);
    for (const s of wantSources!) {
      const line = sourceLine(lang, s, turn.web?.at);
      if (!line || line.includes("{")) bad.push(`seed ${seed}: bad source line ${line}`);
      if (lang === "ar" && s.opened && /[0-9]/.test(line.replace(hostOf(s.url), ""))) bad.push(`seed ${seed}: western digits in Arabic time: ${line}`);
    }
  }
  if (shape === 2 && !webFailedLine(lang, turn.web!.failed!).includes(lang === "en" ? "may be old" : "ممكن تكون قديمة")) bad.push(`seed ${seed}: failure line without "may be old"`);
  // saved and reopened: the same on screen
  if (shape !== 0 && shape !== 3) {
    const back = fromSaved({ user: q, answer: turn.answer, thinking: "", job: "General", model: "brain", why: "best", finish: "stop", first_ms: 1, total_ms: 2, load_ms: 0, ask: null,
      web: { query: q, at: turn.web?.at ?? "", sources: turn.web?.sources ?? [], failed: turn.web?.failed ?? null } });
    if (JSON.stringify(back.web?.sources) !== JSON.stringify(shape === 1 ? turn.web?.sources : undefined) || back.web?.failed !== turn.web?.failed) bad.push(`seed ${seed}: reopened differently`);
    if (metaLine(lang, back, {}) !== metaLine(lang, { ...turn, done: back.done }, {})) bad.push(`seed ${seed}: reopened meta differs`);
  }
  return bad;
}
const run = (from: number, n: number) => { const out: string[] = []; for (let s = from; s < from + n && out.length < 5; s++) out.push(...check(s)); return out.slice(0, 5); };

describe("web search on screen: generator", () => {
  it("10,000 random turns", () => expect(run(1, 10_000)).toEqual([]));
  it("held-out 10,000", () => expect(run(8_100_001, 10_000)).toEqual([]));
  it("2,500 sample", () => expect(run(4242, 2_500)).toEqual([]));
});

describe("every line exists in both languages", () => {
  it("reasons, private kinds, failures, stop", () => {
    for (const lang of ["en", "ar"] as Lang[]) {
      for (const x of REASONS) expect(webWhy(lang, x)).toBe(t(lang, `web.why.${x}` as never));
      for (const f of FAILS) expect(webFailedLine(lang, f)).toBe(t(lang, `web.failed.${f}` as never));
      for (const k of KINDS) expect(privateLine(lang, [k])).toContain(t(lang, `web.kind.${k}` as never));
      expect(errorLine(lang, "stopped")).toBe(t(lang, "chat.err.stopped"));
    }
    // a brand-new code from Rust still reads as a sentence (never a raw key)
    expect(webWhy("en", "brand_new")).toBe(t("en", "web.why.chosen"));
    expect(webFailedLine("ar", "brand_new")).toBe(t("ar", "web.failed.service"));
    expect(privateLine("en", ["brand_new"])).toBe("This has something private");
  });
  it("private kinds are listed once, joined naturally", () => {
    expect(privateLine("en", ["name", "money"])).toBe("This has a client's name and an amount");
    expect(privateLine("en", ["name", "phone", "phone", "money"])).toBe("This has a client's name, a phone number and an amount");
    expect(privateLine("ar", ["name", "phone"])).toBe("ده فيه اسم عميل ورقم تليفون");
  });
});

describe("exact helpers", () => {
  it("host and time", () => {
    expect(hostOf("https://www.nbe.com.eg/en/rates?x=1")).toBe("nbe.com.eg");
    expect(hostOf("not a url")).toBe("not a url");
    expect(timeOf("en", "2026-12-04 9:05")).toBe("09:05");
    expect(timeOf("ar", "2026-12-04 10:42")).toBe("١٠:٤٢");
    expect(timeOf("en", "")).toBe("");
    expect(sourceLine("en", { title: "", url: "https://cbe.org.eg", opened: false }, "2026-12-04 10:42")).toBe("cbe.org.eg · summary only");
    expect(sourceLine("ar", { title: "", url: "https://cbe.org.eg", opened: true }, "2026-12-04 10:42")).toBe("cbe.org.eg · اتفتح ١٠:٤٢");
  });
  it("clock is the laptop's local time, zero-padded", () => {
    expect(clock(new Date(2026, 11, 4, 9, 5))).toBe("2026-12-04 09:05");
  });
  it("a turn waiting on the card is not busy, so Ali can type or press a button", () => {
    const tn = apply(newTurn("x"), { kind: "web_ask", reason: "rate", query: "x", clean: null, private: [], no_key: false });
    expect(busy(tn)).toBe(false);
    expect(busy(apply(newTurn("x"), { kind: "searching", query: "x", reason: "rate" }))).toBe(true);
  });
  it("an old saved turn without web data still opens", () => {
    const back = fromSaved({ user: "a", answer: "b", thinking: "", job: "", model: "", why: "", finish: "", first_ms: null, total_ms: 0, load_ms: 0, ask: null });
    expect(back.web).toBeUndefined();
  });
});

describe("Settings → Internet (preview outside the app)", () => {
  it("starts Off with no key; the key never comes back, only its end; bad shapes are refused", async () => {
    expect(await getWebSettings()).toEqual({ auto: false, has_key: false, key_end: "" });
    for (const bad of ["short", "مفتاح عربي طويل", "two words here", "x".repeat(201)]) await expect(setWebKey(bad)).rejects.toBe("Shape");
    const s = await setWebKey("  BSA_test_0123456789WXYZ \n");
    expect(s).toEqual({ auto: false, has_key: true, key_end: "WXYZ" });
    expect(JSON.stringify(s)).not.toContain("0123");
    expect((await setWebAuto(true)).auto).toBe(true);
    expect((await setWebKey("")).has_key).toBe(false);
  });
});
