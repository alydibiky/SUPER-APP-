// Every sentence of the Models screen, checked on 10,000 random screens (+ held-out seeds and the
// 2,500 sample that runs every time): the right number, the right name, no broken placeholders,
// and Arabic digits in Arabic. The rules are checked against small independent oracles.
import { describe, expect, it } from "vitest";
import { gb } from "../src/format";
import type { Lang } from "../src/i18n";
import { previewView, type Decision, type Item, type ItemState, type Job, type Plan, type View } from "../src/models";
import { JOB_ORDER, clock, etaText, itemRole, jobLabel, logLine, nowLine, pct, planLine, stateChip, suggestion } from "../src/modelsText";

function rng(seed: number) {
  let a = seed >>> 0;
  const next = () => { a = (a + 0x6d2b79f5) >>> 0; let t = a; t = Math.imul(t ^ (t >>> 15), t | 1); t ^= t + Math.imul(t ^ (t >>> 7), t | 61); return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };
  return { next, int: (lo: number, hi: number) => lo + Math.floor(next() * (hi - lo + 1)), pick: <T,>(xs: readonly T[]) => xs[Math.floor(next() * xs.length)] };
}
type R = ReturnType<typeof rng>;

const JOBS: Job[] = ["General", "EgyptianArabic", "Coding", "Search", "Photos", "SecondOpinion"];
const STATES: ItemState[] = ["loaded", "loading", "installed", "downloading", "failed", "paused", "missing"];
const ERRORS = ["no_space", "checksum", "size", "network", "disk", "move", "weird_new_code", "old"];
const NAMES = ["Qwen3.8-Flash-Next GSQ-RCO IQ3_S + vision", "Jais-3-MoVA-36B-A4B Q4_K_M", "Gemma 4 31B", "Model عربي 7B", "x", "A very long model name that goes on and on Q8_0"];

function randomView(r: R): View {
  const n = r.int(1, 8);
  const items: Item[] = [];
  for (let i = 0; i < n; i++) {
    const size = r.pick([1, 600, 4082, 18619, 20963, 21332, 64213, r.int(1, 200_000)]);
    const state = r.pick(STATES);
    const jobs = JOBS.filter(() => r.next() < 0.3);
    items.push({
      id: `m${i}`, name: r.pick(NAMES) + (r.next() < 0.5 ? ` #${i}` : ""), jobs, helper_of: i > 0 && jobs.length === 0 && r.next() < 0.5 ? "m0" : null,
      size_mb: size, licence: r.pick(["Apache-2.0", "MIT", "Qwen Community 1.0"]), note_en: "Free.", note_ar: "مجاني.", pinned: r.next() < 0.2, state,
      have_mb: state === "downloading" || state === "paused" || state === "failed" ? r.int(0, size) : state === "missing" ? 0 : size,
      eta_s: state === "downloading" && r.next() < 0.8 ? r.pick([0, 1, 59, 60, 61, 3599, 3600, 3661, r.int(0, 400_000)]) : null,
      error: state === "failed" ? r.pick(ERRORS) : "",
    });
  }
  const ids = items.map((x) => x.id);
  const plans: Plan[] = JOBS.filter(() => r.next() < 0.85).map((job) => {
    const error = r.pick(["", "", "", "nothing_downloaded", "nothing_fits", "manual_too_big"] as const);
    return {
      job, error, model: error ? null : r.pick(ids), why: error ? "" : r.pick(["best", "fallback", "manual"] as const),
      unload: error ? [] : ids.filter(() => r.next() < 0.2), suggest: r.next() < 0.5 ? r.pick(ids) : null,
    };
  });
  const kinds = ["download_started", "download_paused", "download_failed", "arrived", "engine_restarted", "picked", "automatic", "old_kept", "manager"];
  const log: Decision[] = Array.from({ length: r.int(0, 10) }, () => {
    const kind = r.pick(kinds);
    const detail = kind === "download_started" && r.next() < 0.5 ? `resume:${r.int(0, 70000)}` : kind === "manager" ? `${r.pick(JOBS)}>${r.pick([...JOBS, "Bogus", ""])}` : kind === "download_paused" || kind === "old_kept" ? String(r.int(0, 70000)) : kind === "download_failed" ? `${r.pick(ERRORS)}: details` : "";
    return { at_ms: r.int(0, 30 * 3600_000), kind, model: kind === "automatic" ? "" : r.pick(ids), detail };
  });
  return { items, plans, manual: r.next() < 0.3 ? r.pick(ids) : null, log };
}

/** Problems a sentence must never have. Names may hold digits; everything else in Arabic uses ٠-٩. */
function bad(lang: Lang, s: string, names: string[]): string | null {
  if (/[{}]|undefined|NaN|null|Infinity/.test(s)) return "broken placeholder or value";
  if (s.trim() === "" ) return "empty";
  if (lang === "ar") {
    let rest = s;
    for (const n of [...names].sort((a, b) => b.length - a.length)) rest = rest.split(n).join("");
    rest = rest.replace(/SHA-256|Apache-2\.0|Qwen Community 1\.0/g, "");
    if (/[0-9]/.test(rest)) return "Western digit in Arabic: " + rest;
  }
  return null;
}

const toEastern = (lang: Lang, s: string) => (lang === "ar" ? s.replace(/[0-9]/g, (d) => "٠١٢٣٤٥٦٧٨٩"[Number(d)]).replace(/\./g, "٫") : s);

function checkOne(seed: number): string[] {
  const r = rng(seed);
  const v = randomView(r);
  const lang: Lang = r.next() < 0.5 ? "en" : "ar";
  const names = v.items.map((x) => x.name);
  const out: string[] = [];
  const need = (ok: boolean, what: string) => { if (!ok) out.push(`seed ${seed} ${lang}: ${what}`); };
  for (const it of v.items) {
    const chip = stateChip(lang, it);
    const b = bad(lang, chip.text, names); need(!b, `chip ${it.state}: ${b} :: ${chip.text}`);
    if (it.state === "downloading") need(chip.text.includes(toEastern(lang, String(Math.floor(Math.min(100, it.have_mb / it.size_mb * 100))) )), `pct in ${chip.text}`);
    if (it.state === "paused") need(chip.text.includes(toEastern(lang, gb(it.have_mb))) && chip.text.includes(toEastern(lang, gb(it.size_mb))), `paused numbers ${chip.text}`);
    need(chip.tone === ({ loaded: "ok", loading: "work", downloading: "work", installed: "calm", paused: "calm", failed: "warn", missing: "warn" } as const)[it.state], `tone ${it.state}`);
    const role = itemRole(lang, it, v.items);
    need(!bad(lang, role, names), `role ${role}`);
  }
  const now = nowLine(lang, v.items);
  need(!bad(lang, now, names), `now ${now}`);
  for (const p of v.plans) {
    const line = planLine(lang, p, v.items);
    need(!bad(lang, line, names), `plan ${bad(lang, line, names)} :: ${line}`);
    if (!p.error) {
      need(line.includes(v.items.find((x) => x.id === p.model)!.name), `plan names its model: ${line}`);
      for (const u of p.unload) need(line.includes(v.items.find((x) => x.id === u)!.name), `plan names unload ${u}: ${line}`);
    }
  }
  // the ask-first pick, against an oracle
  const hidden = v.items.filter(() => r.next() < 0.2).map((x) => x.id);
  let want: string | null = null;
  for (const j of JOB_ORDER) {
    const p = v.plans.find((q) => q.job === j);
    const it = p?.suggest ? v.items.find((x) => x.id === p.suggest) : undefined;
    if (p?.suggest && !hidden.includes(p.suggest) && it && ["missing", "failed", "paused"].includes(it.state)) { want = it.id; break; }
  }
  need((suggestion(v, hidden)?.item.id ?? null) === want, `suggestion ${suggestion(v, hidden)?.item.id} vs ${want}`);
  for (const d of v.log) {
    const line = logLine(lang, d, v.items);
    need(!bad(lang, line, names), `log ${bad(lang, line, names)} :: ${line}`);
    if (d.model) need(line.includes(v.items.find((x) => x.id === d.model)!.name), `log names model: ${line}`);
    if (d.kind === "download_paused" || d.kind === "old_kept") need(line.includes(toEastern(lang, gb(Number(d.detail)))), `GB: ${line}`);
    if (d.kind === "manager") {
      const to = d.detail.split(">")[1];
      need(lang !== "en" || line.includes(JOBS.includes(to as Job) ? jobLabel("en", to as Job) : "—"), `manager job: ${line}`);
    }
    // an older version is only ever moved aside: the line must never say it was deleted
    if (d.kind === "old_kept") need(lang !== "en" || /Nothing was deleted\./.test(line), `old kept: ${line}`);
  }
  return out;
}

function run(from: number, count: number) {
  const fails: string[] = [];
  for (let s = from; s < from + count; s++) fails.push(...checkOne(s));
  return fails;
}

describe("Models screen sentences: generator", () => {
  it("10,000 random screens", () => expect(run(1, 10_000).slice(0, 5)).toEqual([]));
  it("held-out: 10,000 new seeds", () => expect(run(9_000_001, 10_000).slice(0, 5)).toEqual([]));
  it("2,500 sample (every run)", () => expect(run(424_242, 2_500).slice(0, 5)).toEqual([]));
});

describe("exact rules", () => {
  it("percent rounds down: 100 % only when every byte is there", () => {
    expect([pct(0, 100), pct(99, 100), pct(99.99, 100), pct(100, 100), pct(150, 100), pct(1, 0), pct(NaN, 5)]).toEqual([0, 99, 99, 100, 100, 0, 0]);
    const r = rng(7);
    for (let i = 0; i < 10_000; i++) {
      const size = r.int(1, 200_000), have = r.int(0, size);
      const p = pct(have, size);
      expect(p * size <= have * 100 && (p === 100 || (p + 1) * size > have * 100)).toBe(true);
      if (have < size) expect(p).toBeLessThan(100);
    }
  });
  it("time left reads back to the same seconds", () => {
    const r = rng(8);
    for (let i = 0; i < 10_000; i++) {
      const s = r.pick([0, 1, 59, 60, 3599, 3600, r.int(0, 500_000)]);
      const txt = etaText("en", s);
      const h = Number(/(\d+) h/.exec(txt)?.[1] ?? 0), m = Number(/(\d+) min/.exec(txt)?.[1] ?? 0), sec = Number(/(\d+) s\b/.exec(txt)?.[1] ?? 0);
      // hours drop the seconds (rounded down to the minute), so compare at that precision
      expect(h * 3600 + m * 60 + sec).toBe(s >= 3600 ? Math.floor(s / 60) * 60 : s);
    }
    expect(etaText("ar", 3661)).toBe("١ ساعة ١ دقيقة");
    expect(etaText("en", 61)).toBe("1 min 1 s");
  });
  it("clock reads back", () => {
    expect(clock("en", 0)).toBe("00:00");
    expect(clock("en", 61_000)).toBe("01:01");
    expect(clock("en", 3_661_000)).toBe("1:01:01");
    expect(clock("ar", 61_000)).toBe("٠١:٠١");
  });
  it("an unknown failure code still gives a plain sentence", () => {
    const it0 = previewView().items[0];
    expect(stateChip("en", { ...it0, state: "failed", error: "brand_new" }).text).toBe("Couldn't write to the disk.");
  });
});

describe("the preview uses the real model list", () => {
  const v = previewView();
  it("seven models, real sizes (MB, rounded up) that add up", () => {
    // 2026-12-07: Qwen4-35B-A3B added as the second General/Photos choice (33,512,032,704 bytes = 31,960 MB)
    expect(v.items.map((x) => x.id)).toEqual(["brain", "qwen4", "jais", "search", "rerank", "coder", "gemma"]);
    // B3 (2026-12-06): the 3.5-bit brain, 84,525,205,664 bytes = 80,610 MB (was 64,213 with Q2_0)
    expect(v.items.map((x) => x.size_mb)).toEqual([80610, 31960, 21332, 4082, 610, 20963, 18619]);
    expect(v.preview).toBe(true);
  });
  it("nothing is pinned (B3-U3: the brain and Jais take turns at 64 GB); the reranker helps Search", () => {
    expect(v.items.filter((x) => x.pinned).map((x) => x.id)).toEqual([]);
    expect(itemRole("en", v.items[4], v.items)).toBe("Helps Search in your files sort the results");
    // only the first General model is "the Brain" (bug found 2026-12-07 when Qwen4 was added: both said "the Brain")
    expect(itemRole("en", v.items[0], v.items)).toBe("Everyday questions (the Brain) + Photos");
    expect(itemRole("en", v.items[1], v.items)).toBe("Everyday questions (second choice) + Photos");
  });
  it("the first suggestion is Egyptian Arabic (Jais) only when it is missing; else Coding", () => {
    expect(suggestion(v, [])?.item.id).toBe("coder"); // Jais is downloading, so it isn't offered again
    expect(suggestion(v, ["coder"])).toBe(null);
  });
});
