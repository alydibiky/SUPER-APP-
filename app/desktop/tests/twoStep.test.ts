// T2 (Ali's pick 2026-12-06, "the big brain thinks, but just Jais writes the answer in Arabic"): the screen
// lines of a two-step answer, on a 10,000-case HARD generator of event orders (a switch or not, Jais
// failing to load, a fix, the brain's own answer, Stop, a reopened chat), checked against a second,
// separate calculation; then a held-out set with new seeds.
import { describe, expect, it } from "vitest";
import type { ChatEvent, SavedTurn } from "../src/chat";
import { apply, fromSaved, metaLine, newTurn, routeLine, twoStepLines, workText, writerLine, type Turn } from "../src/chatText";

function rng(seed: number) {
  let a = seed >>> 0;
  return () => { a = (a + 0x6d2b79f5) >>> 0; let t = a; t = Math.imul(t ^ (t >>> 15), t | 1); t ^= t + Math.imul(t ^ (t >>> 7), t | 61); return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };
}
const pick = <T,>(r: () => number, xs: T[]) => xs[Math.floor(r() * xs.length)];

const BRAINS: [string, string][] = [["Qwen3.8-Flash-Next GSQ-RCO IQ3_S + vision", "Qwen3.8"], ["  Qwen3.8-Flash-Next ", "Qwen3.8"], ["Llama-3.3-70B", "Llama-3.3"]];
const JAIS: [string, string][] = [["Jais-3-MoVA-36B-A4B Q4_K_M", "Jais-3"], ["Jais-3", "Jais-3"], ["Mistral-7B", "Mistral"]];
const CHUNKS = ["Subtotal 8,551.50. ", "VAT 15% = 1,282.73.\n", "  RESULT: total 9,834.23", "‏المجموع ١٢٣٫٥ ", "RESULT:", " 10% off → 8,850.80 🙂", "\n\n"];

/** The second calculation: one decimal, at least 0.1 s, as "switched in X s". */
const sw = (ms: number) => (ms > 0 ? ` · switched in ${(Math.round(Math.max(ms, 100) / 100) / 10).toFixed(1)} s` : "");

function run(seed: number, n: number) {
  const r = rng(seed);
  const bad: string[] = [];
  const shapes = new Set<string>();
  for (let i = 0; i < n; i++) {
    const [bName, bShort] = pick(r, BRAINS);
    const [jName, jShort] = pick(r, JAIS);
    const names = { brain: bName, jais: jName };
    const ms1 = pick(r, [0, 0, 40, 9_400, 61_250]);
    const ms2 = pick(r, [0, 99, 6_100, 6_149, 120_000]);
    // "fail2": Jais came in (step 2 line sent) but gave no answer → the brain's own answer, step 2 hidden
    const outcome = pick(r, ["ok", "fixed", "brain", "load", "stopped1", "stopped2", "fail2"] as const);
    const chunks = Array.from({ length: 1 + Math.floor(r() * 5) }, () => pick(r, CHUNKS));
    const reopen = r() < 0.3;
    shapes.add([bShort, jShort, ms1, ms2, outcome, chunks.length, reopen, chunks[0].length].join("|"));

    const ev: ChatEvent[] = [
      { kind: "plan", job: "EgyptianArabic", sure: true, model: "brain", why: "best", unload: [] },
      { kind: "route", model: "brain", job: "EgyptianArabic", load_ms: ms1, other: null, step: 1 },
      ...chunks.map((c): ChatEvent => ({ kind: "work", text: c, all: false })),
    ];
    const work = chunks.join("");
    let answer = "";
    if (outcome === "fail2") {
      ev.push({ kind: "route", model: "jais", job: "EgyptianArabic", load_ms: ms2, other: null, step: 2 });
      answer = work;
      ev.push({ kind: "work", text: "", all: true }, { kind: "replace", text: answer } as ChatEvent, { kind: "writer", state: "load" });
    } else if (outcome === "stopped1" || outcome === "load") {
      if (outcome === "load") ev.push({ kind: "loading", model: "jais" });
      answer = work;
      ev.push({ kind: "work", text: "", all: true }, { kind: "replace", text: answer } as ChatEvent);
      if (outcome === "load") ev.push({ kind: "writer", state: "load" });
    } else {
      if (ms2 > 0) ev.push({ kind: "loading", model: "jais" });
      ev.push({ kind: "route", model: "jais", job: "EgyptianArabic", load_ms: ms2, other: null, step: 2 }, { kind: "token", text: "أهلاً يا فندم ٩٬٨٣٤٫٢٣" });
      answer = "أهلاً يا فندم ٩٬٨٣٤٫٢٣";
      if (outcome === "fixed") { answer = "أهلاً ٩٬٨٣٤٫٢٣ تمام"; ev.push({ kind: "replace", text: answer } as ChatEvent); }
      if (outcome === "brain") { answer = work; ev.push({ kind: "work", text: "", all: true }, { kind: "replace", text: answer } as ChatEvent); }
      if (outcome !== "stopped2") ev.push({ kind: "writer", state: outcome });
    }
    const jaisWrote = outcome === "ok" || outcome === "fixed" || outcome === "stopped2";
    const brainOwn = outcome === "brain" || outcome === "load" || outcome === "stopped1" || outcome === "fail2";
    const model = outcome === "load" || outcome === "stopped1" || outcome === "fail2" ? "brain" : "jais";
    ev.push({ kind: "done", model, finish: outcome.startsWith("stopped") ? "stopped_by_you" : "stop", first_ms: 300, total_ms: 9_000, load_ms: jaisWrote || outcome === "brain" ? ms2 : 0 });
    // the screen also shows the moment before "done" arrives
    const midway = !reopen && r() < 0.4;
    let tn: Turn = newTurn("عايز رد للعميل");
    for (const e of midway ? ev.slice(0, -1) : ev) tn = apply(tn, e);
    if (reopen) {
      const s: SavedTurn = { user: tn.user, answer: tn.answer, thinking: "", job: "EgyptianArabic", model: tn.model ?? "", why: "best", finish: tn.done?.finish ?? "stop", first_ms: 300, total_ms: 9_000, load_ms: tn.loadMs ?? 0, ask: null,
        think: tn.think ? { model: tn.think.model, load_ms: tn.think.loadMs, text: tn.think.text } : null, writer: tn.writer ?? "" };
      tn = fromSaved(JSON.parse(JSON.stringify(s)));
    }
    const fail = (w: string) => bad.push(`#${i} ${outcome} ${w}`);

    const lines = twoStepLines("en", tn, names);
    if (!lines) { fail("no step lines"); continue; }
    if (lines[0] !== `🔀 Step 1: ${bShort} (big brain) works it out${sw(ms1)}`) fail(`step 1: ${lines[0]}`);
    const want2 = outcome === "load" || outcome === "stopped1" || outcome === "fail2" ? "" : `🔀 Step 2: ${jShort} writes it in Egyptian Arabic${sw(ms2)}`;
    if (lines[1] !== want2) fail(`step 2: ${lines[1]} want ${want2}`);
    // shown once: when the brain's own answer is the reply, the work box is empty
    const wantWork = brainOwn ? "" : work;
    if ((tn.think?.text ?? "") !== wantWork) fail(`work ${JSON.stringify(tn.think?.text)}`);
    if (tn.answer !== answer) fail(`answer ${tn.answer}`);
    if (/RESULT:/.test(workText(tn.think?.text ?? ""))) fail("RESULT marker shown");
    const wl = writerLine("en", tn);
    const wantW = outcome === "fixed" ? "Code checked the numbers: Jais changed one, was told, and fixed it." : outcome === "brain" ? "Jais kept changing a number, so this is the big brain's own answer (its numbers are checked)." : outcome === "load" || outcome === "fail2" ? "Jais couldn't answer, so this is the big brain's own answer." : "";
    if (wl !== wantW) fail(`writer line ${wl}`);
    if (routeLine("en", tn, names) !== "") fail("a one-model route line on a two-step answer");
    // a switch time is said once: on the step lines, never again under the answer (found on the T2 screenshot)
    if (/loaded in|switched in/.test(metaLine("en", tn, names))) fail(`time said twice: ${metaLine("en", tn, names)}`);
    if (/\{\w+\}|undefined|NaN/.test(lines.join("") + wl)) fail("placeholder left");
  }
  return { bad, shapes: shapes.size };
}

describe("T2: two-step lines", () => {
  it("10,000 HARD cases match the second calculation", () => {
    const { bad, shapes } = run(20_261_206, 10_000);
    console.log(`T2 lines 10k HARD: ${bad.length} wrong; shapes ${shapes} (${(shapes / 100).toFixed(1)} %)`);
    expect(bad.slice(0, 6)).toEqual([]);
    expect(shapes).toBeGreaterThanOrEqual(6_000);
  });
  it("held-out seeds", () => {
    for (const seed of [7, 4_242, 9_090_909]) expect(run(seed, 2_500).bad.slice(0, 4)).toEqual([]);
  });
  it("Ali's example, as the mock-up showed it", () => {
    let tn = newTurn("عايز رد للعميل");
    for (const e of [
      { kind: "plan", job: "EgyptianArabic", sure: true, model: "brain", why: "best", unload: [] },
      { kind: "route", model: "brain", job: "EgyptianArabic", load_ms: 9_400, other: null, step: 1 },
      { kind: "work", text: "Total 9,834.23.\nRESULT: total 9,834.23 KWD", all: false },
      { kind: "route", model: "jais", job: "EgyptianArabic", load_ms: 6_100, other: null, step: 2 },
    ] as ChatEvent[]) tn = apply(tn, e);
    const names = { brain: "Qwen3.8-Flash-Next GSQ-RCO IQ3_S + vision", jais: "Jais-3-MoVA-36B-A4B Q4_K_M" };
    expect(twoStepLines("en", tn, names)).toEqual(["🔀 Step 1: Qwen3.8 (big brain) works it out · switched in 9.4 s", "🔀 Step 2: Jais-3 writes it in Egyptian Arabic · switched in 6.1 s"]);
    expect(workText(tn.think!.text)).toBe("Total 9,834.23.\ntotal 9,834.23 KWD");
    // a one-model answer has no step lines
    expect(twoStepLines("en", newTurn("hi"), names)).toBeNull();
  });
});
