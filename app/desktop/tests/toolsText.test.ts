// The AI's tools in the chat (X-AI maths, M-AI memory) and code's number check (AI1): every line in both
// languages, Ali's words and the maths kept exactly (inside ⁨…⁩), Undo only for a newly saved fact, the
// "✎" correction the same live and when the chat is reopened. Then a generator: 10,000 + held-out seeds,
// plus a 2,500 sample every run, with HARD cases (Arabic digits, direction marks, emoji, long text).
import { describe, expect, it } from "vitest";
import { apply, fromSaved, newTurn } from "../src/chatText";
import { addToolEvent, canUndo, checkWarns, toolCheckLine, toolDoneLine, toolWorkingLine } from "../src/toolsText";
import type { SavedTurn, ToolCheck, ToolNote } from "../src/chat";

const ISO = (x: string) => `⁨${x}⁩`;
const OUT = ISO("x\u00a0=\u00a010 ; x\u00a0=\u00a015"); // each answer kept on one line
const maths: ToolNote = { tool: "maths", ok: true, input: "solve: x^2 - 25*x + 150 = 0", output: "x = 10 ; x = 15", kind: "exact", checked: true };

describe("tool lines, exact", () => {
  it("maths", () => {
    expect(toolWorkingLine("en", maths)).toBe(`🧮 Working it out: ${ISO(maths.input)}…`);
    expect(toolDoneLine("en", maths)).toBe(`🧮 Maths: ${ISO(maths.input)} → ${OUT} · ✓ checked`);
    expect(toolDoneLine("ar", maths)).toBe(`🧮 حساب: ${ISO(maths.input)} ← ${OUT} · ✓ اتراجعت`);
    expect(toolDoneLine("en", { ...maths, checked: false, kind: "approximate" })).toBe(`🧮 Maths: ${ISO(maths.input)} → ${OUT} · approximate`);
    expect(toolDoneLine("en", { ...maths, ok: false, output: "unsafe" })).toBe(`🧮 The maths tool couldn't read: ${ISO(maths.input)}`);
  });
  it("remember and recall", () => {
    const fact = "LTM 1100 day rate in Kuwait: 1,200 KWD";
    const saved: ToolNote = { tool: "remember", ok: true, input: fact, output: "saved", group: "prices", memory_id: 7 };
    expect(toolDoneLine("en", saved)).toBe(`🧠 Remembered (prices): ${ISO(fact)}`);
    expect(toolDoneLine("ar", saved)).toBe(`🧠 افتكرت (أسعار): ${ISO(fact)}`);
    expect(canUndo(saved)).toBe(true);
    expect(canUndo({ ...saved, output: "already" })).toBe(false);
    expect(canUndo({ ...saved, memory_id: undefined })).toBe(false);
    expect(toolDoneLine("en", { ...saved, output: "already" })).toBe(`🧠 Already remembered: ${ISO(fact)}`);
    expect(toolDoneLine("en", { ...saved, ok: false, output: "refused:password" })).toBe("🔒 Not saved: it looks like a password. For your safety it isn't kept.");
    // a refused password never shows the password itself
    expect(toolDoneLine("ar", { ...saved, ok: false, input: "كلمة السر Nile2026", output: "refused:password" })).not.toContain("Nile2026");
    expect(toolDoneLine("ar", { ...saved, ok: false, output: "refused:full" })).toBe("🧠 ماتحفظتش: الذاكرة مليانة (٥,٠٠٠ معلومة).");
    expect(toolDoneLine("en", { ...saved, ok: false, output: "refused:disk" })).toBe("🧠 Not saved.");
    expect(toolDoneLine("en", { ...saved, group: "cranes" })).toBe(`🧠 Remembered (other): ${ISO(fact)}`);
    expect(toolDoneLine("en", { tool: "recall", ok: true, input: "الساير", output: "2" })).toBe(`🔎 Looked in memory for ${ISO("الساير")}: 2 found`);
    expect(toolDoneLine("ar", { tool: "recall", ok: true, input: "الساير", output: "0" })).toBe(`🔎 دوّرت في الذاكرة على ${ISO("الساير")}: مالقيتش حاجة`);
  });
  it("the number check", () => {
    const ok: ToolCheck = { numbers: 6, unknown: [], verdict: "ok" };
    expect(toolCheckLine("en", ok)).toBe("✓ Checked by code: all 6 numbers match the tools' results.");
    // one number "isn't", several "aren't" (found on the Ask Claude screenshot)
    for (const verdict of ["fixed", "still_unknown", "model_says_ok", "unsure"]) {
      expect(toolCheckLine("en", { numbers: 3, unknown: ["16"], verdict }), verdict).toMatch(/16⁩? (wasn't|isn't|still isn't)/);
      expect(toolCheckLine("en", { numbers: 3, unknown: ["855.15", "2,600"], verdict }), verdict).toMatch(/2,600⁩? (weren't|aren't|still aren't)/);
    }
    // an answer with no numbers ("I wrote the letter") shows no check line, never "all 0 numbers"
    expect(toolCheckLine("en", { numbers: 0, unknown: [], verdict: "ok" })).toBe("");
    expect(toolCheckLine("ar", ok)).toBe("✓ الكود راجع: كل الأرقام (٦) مطابقة لنتايج الأدوات.");
    const fixed: ToolCheck = { numbers: 2, unknown: ["16"], verdict: "fixed", fix: "x = 15" };
    expect(toolCheckLine("en", fixed)).toBe(`✎ Checked by code before showing: ${ISO("16")} wasn't in the tools' results, so the AI rewrote the answer.`);
    expect(checkWarns(fixed)).toBe(false);
    const said: ToolCheck = { numbers: 2, unknown: ["96", "4.5"], verdict: "model_says_ok" };
    expect(toolCheckLine("ar", said)).toBe(`⚠ الكود راجع: ${ISO("96")}، ${ISO("4.5")} مش موجود في نتايج الأدوات؛ الذكاء الاصطناعي بيقول إنه حسبه منها.`);
    expect(checkWarns(said)).toBe(true);
    expect(checkWarns({ ...said, verdict: "unchecked" })).toBe(true);
  });
  it("live turn: working line → done line; held, checked, then replaced; the same reopened", () => {
    let tn = apply(newTurn("حل x² − 25x + 150 = 0"), { kind: "checking" });
    expect(tn.checking).toBe(true);
    tn = apply(tn, { kind: "tool", phase: "call", note: { ...maths, ok: false, output: "" } });
    expect(tn.tools).toEqual([{ note: { ...maths, ok: false, output: "" }, done: false }]);
    tn = apply(tn, { kind: "tool", phase: "done", note: maths });
    expect(tn.tools).toEqual([{ note: maths, done: true }]);
    expect(tn.answer).toBe(""); // held: nothing shown yet
    tn = apply(tn, { kind: "replace", text: "The answers are x = 10 and x = 15." });
    tn = apply(tn, { kind: "tool_check", check: { numbers: 2, unknown: ["16"], verdict: "fixed", fix: "The answers are x = 10 and x = 15." } });
    expect(tn.answer).toBe("The answers are x = 10 and x = 15.");
    expect(tn.answer).not.toContain("16");
    expect(tn.checking).toBe(false);
    expect(toolCheckLine("en", tn.toolCheck!)).toBe(`✎ Checked by code before showing: ${ISO("16")} wasn't in the tools' results, so the AI rewrote the answer.`);
    expect(toolCheckLine("en", { numbers: 1, unknown: ["17"], verdict: "still_unknown" })).toBe(`⚠ Checked by code: the AI rewrote the answer, but ${ISO("17")} still isn't in the tools' results.`);
    expect(checkWarns({ numbers: 1, unknown: ["17"], verdict: "still_unknown" })).toBe(true);
    expect(tn.user).toBe("حل x² − 25x + 150 = 0");
    // what Rust saves (chat.rs record): the same answer text, the done notes, the check
    const saved: SavedTurn = { user: tn.user, answer: tn.answer, thinking: "", job: "", model: "", why: "", finish: "stop", first_ms: 1, total_ms: 2, load_ms: 0, ask: null, tools: [maths], tool_check: tn.toolCheck };
    const back = fromSaved(saved);
    expect(back.answer).toBe(tn.answer);
    expect(back.tools).toEqual(tn.tools);
    expect(back.toolCheck).toEqual(tn.toolCheck);
    expect(fromSaved({ ...saved, tools: undefined, tool_check: undefined }).tools).toBeUndefined();
  });
  it("two calls of the same tool: each done replaces its own working line, in order", () => {
    let l = addToolEvent(undefined, "call", { ...maths, input: "a" });
    l = addToolEvent(l, "call", { ...maths, input: "b" });
    l = addToolEvent(l, "done", { ...maths, input: "a", output: "1" });
    expect(l.map((x) => [x.note.input, x.done])).toEqual([["a", true], ["b", false]]);
    l = addToolEvent(l, "done", { ...maths, input: "b", output: "2" });
    expect(l.every((x) => x.done)).toBe(true);
    // a done without a call (old chats) is still shown
    expect(addToolEvent([], "done", maths)).toEqual([{ note: maths, done: true }]);
  });
});

// ---------- generator ----------
function rng(s: number) { let x = s * 2654435761 >>> 0 || 1; return () => { x ^= x << 13; x >>>= 0; x ^= x >>> 17; x ^= x << 5; x >>>= 0; return x; }; }
const AR = "٠١٢٣٤٥٦٧٨٩";
const FACTS = ["الساير بيدفع بعد {d} يوم", "Al-Sayer pays after {d} days", "LTM 1100 day rate {d} KWD", "ونش 50 طن في الشيخ زايد {d} جنيه", "Ali likes tea ☕ {d}", "حسن علام  عايز ونش {d} طن"];
const EXPRS = ["x^2 - 25*x + 150 = 0", "integrate(sin(x)*x, x)", "[[12,3],[4,5]]", "1200 * 0.15", "diff(x^3, x)", "2*x + 3 = {d}"];
const GROUPS = ["prices", "clients", "companies", "people", "preferences", "other", "cranes"];
const OUTS = ["saved", "already", "refused:password", "refused:key", "refused:card", "refused:full", "refused:empty", "refused:long", "refused:group", "refused:disk"];

function run(seed: number, n: number) {
  const r = rng(seed);
  const pick = <T,>(a: T[]) => a[r() % a.length];
  const shapes = new Set<string>(); const fails: string[] = [];
  for (let i = 0; i < n; i++) {
    const lang = r() % 2 ? "ar" : "en";
    const hard = r() % 2 === 0;
    let d = String(r() % 100000);
    if (hard && r() % 2) d = d.replace(/\d/g, (c) => AR[+c]);
    let input = pick(r() % 2 ? FACTS : EXPRS).replace("{d}", d);
    if (hard && r() % 3 === 0) input = "‏" + input + "  \n ";
    if (hard && r() % 5 === 0) input = input.repeat(12); // long text is cut, never broken
    const kind = r() % 5;
    let line: string; let want: string[] = []; let secret = ""; let later = false; // later: no Arabic yet (English-first rule)
    if (kind === 0) { const note: ToolNote = { tool: "maths", ok: r() % 4 !== 0, input, output: "x = " + d, kind: pick(["exact", "approximate", ""]), checked: r() % 2 === 0 }; line = toolDoneLine(lang, note); want = Array.from(input).length <= 120 ? [ISO(input)] : []; shapes.add(`m${note.ok}${note.checked}${note.kind}`); }
    else if (kind === 1) { const out = pick(OUTS); const note: ToolNote = { tool: "remember", ok: !out.startsWith("refused"), input, output: out, group: pick(GROUPS), memory_id: out === "saved" ? i : undefined }; line = toolDoneLine(lang, note); if (["saved", "already"].includes(out) && Array.from(input).length <= 120) want = [ISO(input)]; if (out.startsWith("refused:")) secret = input; shapes.add(`r${out}`); if (canUndo(note) !== (out === "saved")) fails.push(`${seed}#${i} undo wrong for ${out}`); }
    else if (kind === 2) { const k = r() % 15; line = toolDoneLine(lang, { tool: "recall", ok: true, input, output: String(k) }); shapes.add(`q${k > 0}`); }
    else if (kind === 3) { const unknown = Array.from({ length: r() % 3 }, () => (r() % 2 ? d : String(r() % 999))); const c: ToolCheck = { numbers: unknown.length + (r() % 9), unknown, verdict: unknown.length ? pick(["fixed", "still_unknown", "model_says_ok", "unchecked"]) : "ok", fix: "x" }; line = toolCheckLine(lang, c); later = line === toolCheckLine("en", c); want = unknown.map(ISO); shapes.add(`c${c.verdict}${unknown.length}`); }
    else { line = toolWorkingLine(lang, { tool: pick(["maths", "remember", "recall"]), ok: false, input, output: "" }); shapes.add("w"); }
    shapes.add(lang + hard);
    const why = /\{\w+\}|undefined|null|NaN/.test(line) ? "placeholder"
      : want.find((w) => !line.includes(w)) ? "words changed"
      : secret && line.includes(secret.trim()) ? "refused text shown"
      : lang === "ar" && !later && !/[؀-ۿ]/.test(line) ? "not Arabic"
      : Array.from(line).length > 420 ? "too long" : "";
    if (why && fails.length < 5) fails.push(`${seed}#${i} ${why}: ${line}`);
  }
  return { shapes: shapes.size, fails };
}

describe("tool lines, generator", () => {
  it("2,500 sample every run", () => { const x = run(43, 2500); expect(x.fails).toEqual([]); expect(x.shapes).toBeGreaterThanOrEqual(30); });
  it("10,000 + held-out", () => { for (const s of [8, 77003]) { const x = run(s, 10000); expect(x.fails).toEqual([]); } });
});

describe("calc tool lines (Task 28 wired in, 2026-12-10)", () => {
  it("the exact answer, checked; unknown said plainly; failures not hidden", async () => {
    const { toolDoneLine, toolWorkingLine } = await import("../src/toolsText");
    const base = { input: "50 t to kN", output: "50 t = 490.3325 kN", kind: "units" };
    expect(toolDoneLine("en", { tool: "calc", ok: true, ...base }).replace(/[⁨⁩]/g, "")).toBe("🧮 50 t = 490.3325 kN · ✓ checked");
    expect(toolDoneLine("en", { tool: "calc", ok: false, input: "weather?", output: "unknown" }).replace(/[⁨⁩]/g, "")).toBe("🧮 The calculator didn't understand: weather?");
    expect(toolDoneLine("en", { tool: "calc", ok: false, input: "x", output: "helper" }).replace(/[⁨⁩]/g, "")).toBe("🧮 The calculator couldn't answer: x");
    expect(toolWorkingLine("en", { tool: "calc", ok: true, input: "VAT on 12,500 EGP", output: "" }).replace(/[⁨⁩]/g, "")).toBe("🧮 Calculating: VAT on 12,500 EGP…");
  });
});
