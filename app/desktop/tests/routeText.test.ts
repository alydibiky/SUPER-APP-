// R (R-U1–R-U3, Ali's OK 2026-12-06): the switch line before the answer, the model line after it, and
// "Answer with the big brain instead". A 10,000-case generator (HARD mode) + a held-out set.
import chatRs from "../src-tauri/src/chat.rs?raw";
import { describe, expect, it } from "vitest";
import { apply, fromSaved, metaLine, newTurn, offerBrain, routeLine, secs, type Turn } from "../src/chatText";
import { localDigits } from "../src/i18n";
import type { ChatEvent, SavedTurn } from "../src/chat";

const names: Record<string, string> = { jais: "Jais-3", brain: "Qwen3 Next (big brain)", coder: "Qwen Coder", "مودل": "موديل عربي" };

function rng(seed: number) {
  let a = seed >>> 0;
  return () => { a = (a + 0x6d2b79f5) >>> 0; let t = a; t = Math.imul(t ^ (t >>> 15), t | 1); t ^= t + Math.imul(t ^ (t >>> 7), t | 61); return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };
}
const pick = <T,>(r: () => number, xs: T[]) => xs[Math.floor(r() * xs.length)];

type Case = { turn: Turn; lang: "en" | "ar"; shape: string; want: { line: boolean; offer: string | null; s: string } };

/** A turn built from the real events, the way the screen builds it. */
function makeCase(r: () => number, hard: boolean): Case {
  const lang = pick(r, ["en", "ar"] as const);
  const job = pick(r, ["General", "EgyptianArabic", "Coding", "Search", "Photos", "SecondOpinion", ...(hard ? ["Tool", "Weird"] : [])]);
  const tool = job === "Tool";
  const model = tool ? pick(r, ["calculator", "calendar", "money"]) : pick(r, ["jais", "brain", "coder", ...(hard ? ["unknown-model", "مودل"] : [])]);
  const why = tool ? pick(r, ["tool_exact", "tool_date", "money_rate", "hijri"]) : pick(r, ["best", "fallback", "manual"]);
  const brainThere = r() < 0.8;
  const other = tool || !brainThere || model === "brain" ? null : "brain";
  // a third with no switch; otherwise any load time (seconds to a minute), plus HARD edges
  const loadMs = r() < 0.33 ? 0 : hard && r() < 0.15 ? pick(r, [1, 49, 50, 99, 100, 149, 150, 99_999_999]) : 100 + Math.floor(r() * 60_000);
  const finish = pick(r, ["stop", "stop", "length", "stopped_by_you"]);
  const err = hard && r() < 0.1;
  const user = hard ? pick(r, ["  ازاي  أحسب‏ الضريبة ؟ ", "what's 15% of ٢٬٦٠٠ 🏗️", "Quote\nAl-Sayer", "لل"]) : pick(r, ["ازاي أحسب الضريبة؟", "What is a crane?"]);
  let turn = newTurn(user);
  const evs: ChatEvent[] = [{ kind: "plan", job, sure: true, model, why, unload: loadMs ? ["x"] : [] }];
  if (loadMs) evs.push({ kind: "loading", model });
  if (!tool) evs.push({ kind: "route", model, job, load_ms: loadMs, other });
  evs.push({ kind: "token", text: "answer" });
  evs.push(err ? { kind: "error", code: "engine", detail: "" } : { kind: "done", model, finish, first_ms: 300, total_ms: 900, load_ms: loadMs });
  for (const e of evs) turn = apply(turn, e);
  // HARD: a reopened chat (saved, then read back) must say the same
  const reopen = hard && !err && r() < 0.3;
  if (reopen) {
    const saved: SavedTurn = { user, answer: turn.answer, thinking: "", job, model, why, finish, first_ms: 300, total_ms: 900, load_ms: tool ? 0 : loadMs, ask: null, web: null, other } as unknown as SavedTurn;
    turn = fromSaved(saved);
  }
  const line = !tool && loadMs > 0;
  const offer = !tool && !err && finish !== "stopped_by_you" && other !== null && other !== model ? other : null;
  return { turn, lang, shape: [lang, job, model, why, secs(loadMs), !!other, finish, err, reopen].join("|"), want: { line, offer, s: localDigits(lang, secs(Math.max(loadMs, 100))) } };
}

function check(c: Case): string | null {
  const line = routeLine(c.lang, c.turn, names);
  if (!!line !== c.want.line) return `line ${line ? "shown" : "missing"}`;
  if (line) {
    if (!line.includes(`${c.want.s} s`)) return `seconds: ${line}`;
    if (!line.includes(names[c.turn.model!] ?? c.turn.model!)) return `model name: ${line}`;
    if (!line.startsWith("🔀 ")) return `mark: ${line}`;
    if (/\{\w+\}/.test(line)) return `placeholder left: ${line}`;
    if (c.turn.why === "manual" && !line.includes("Your pick")) return `manual not said: ${line}`;
    if (c.turn.why !== "best" && /\bthe (big brain|Arabic expert|coder|file finder|photo reader|second opinion)\b/.test(line)) return `title on a stand-in: ${line}`;
    if (/(^|[^\d٠-٩])(0\.0|٠٫٠) s/.test(line)) return `zero seconds: ${line}`;
  }
  // the load time is said once: before the answer when the line shows, else after it
  const meta = metaLine(c.lang, c.turn, names);
  if (line && /loaded in|اتحمّل/.test(meta)) return `said twice: ${meta}`;
  if (offerBrain(c.turn) !== c.want.offer) return `offer ${offerBrain(c.turn)} ≠ ${c.want.offer}`;
  return null;
}

function run(seed: number, n: number, hard: boolean) {
  const r = rng(seed);
  const wrong: string[] = [];
  const shapes = new Set<string>();
  for (let i = 0; i < n; i++) {
    const c = makeCase(r, hard);
    shapes.add(c.shape);
    const bad = check(c);
    if (bad) wrong.push(bad);
  }
  return { wrong, shapes: shapes.size };
}

describe("R: router line + big brain", () => {
  it("Ali's mock-up example word for word", () => {
    let t = newTurn("ازاي أحسب ضريبة القيمة المضافة على عرض السعر؟");
    for (const e of [
      { kind: "plan", job: "EgyptianArabic", sure: true, model: "jais", why: "best", unload: ["brain"] },
      { kind: "loading", model: "jais" },
      { kind: "route", model: "jais", job: "EgyptianArabic", load_ms: 6100, other: "brain" },
      { kind: "token", text: "ضريبة القيمة المضافة = المجموع × ١٤٪" },
      { kind: "done", model: "jais", finish: "stop", first_ms: 800, total_ms: 3000, load_ms: 6100 },
    ] as ChatEvent[]) t = apply(t, e);
    expect(routeLine("en", t, names)).toBe("🔀 Arabic question → the Arabic expert (Jais-3) · loaded in 6.1 s");
    expect(offerBrain(t)).toBe("brain");
    expect(metaLine("en", t, names)).not.toMatch(/loaded in/);
  });

  it("no switch = no line; the brain itself is not offered; a stopped answer is not offered", () => {
    const base = apply(apply(newTurn("hi"), { kind: "plan", job: "General", sure: true, model: "brain", why: "best", unload: [] }), { kind: "route", model: "brain", job: "General", load_ms: 0, other: null });
    expect(routeLine("en", base, names)).toBe("");
    expect(offerBrain(apply(base, { kind: "done", model: "brain", finish: "stop", first_ms: 1, total_ms: 2, load_ms: 0 }))).toBeNull();
    const j = apply(apply(newTurn("x"), { kind: "plan", job: "Coding", sure: true, model: "coder", why: "best", unload: [] }), { kind: "route", model: "coder", job: "Coding", load_ms: 0, other: "brain" });
    expect(offerBrain(apply(j, { kind: "done", model: "coder", finish: "stopped_by_you", first_ms: 1, total_ms: 2, load_ms: 0 }))).toBeNull();
    expect(offerBrain(apply(j, { kind: "done", model: "coder", finish: "stop", first_ms: 1, total_ms: 2, load_ms: 0 }))).toBe("brain");
  });

  it("an older engine with no route event: the line comes with the answer's end, said once", () => {
    let t = newTurn("x");
    for (const e of [{ kind: "plan", job: "General", sure: true, model: "brain", why: "best", unload: [] }, { kind: "done", model: "brain", finish: "stop", first_ms: 1, total_ms: 2, load_ms: 4200 }] as ChatEvent[]) t = apply(t, e);
    expect(routeLine("en", t, names)).toBe("🔀 Everyday question → the big brain (Qwen3 Next (big brain)) · loaded in 4.2 s");
    expect(metaLine("en", t, names)).not.toMatch(/loaded in/);
  });

  it("Rust sends the route event with exactly the fields the screen reads", () => {
    expect(chatRs).toMatch(/Route \{\s*model: String,\s*job: String,\s*load_ms: u64,\s*other: Option<String>,/);
  });

  it("10,000 cases (HARD mode): 0 wrong, many shapes", () => {
    const { wrong, shapes } = run(20261206, 10_000, true);
    console.log(`R 10k HARD: wrong ${wrong.length}, shapes ${shapes} (${((shapes / 10_000) * 100).toFixed(1)} %)`, wrong.slice(0, 5));
    expect(wrong).toEqual([]);
    expect(shapes).toBeGreaterThan(1500);
  });

  it("held-out (new seeds) + plain 2,500 sample", () => {
    for (const seed of [7, 99_001, 424_242]) expect(run(seed, 3000, true).wrong).toEqual([]);
    expect(run(1, 2500, false).wrong).toEqual([]);
  });
});
