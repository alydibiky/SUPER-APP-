// Every line of the maths card and panel (X-U1–U4, Ali's picks 2026-12-05), decided here so it is
// tested; the screen only draws them. Maths is isolated (LTR) so Arabic around it can't flip it.
import type { MathsDetail, MathsReq, MathsStep } from "./chat";
import { localDigits, t, type Key, type Lang } from "./i18n";

const LTR = (s: string) => "⁨" + s + "⁩";
export const OPS = ["solve", "diff", "integrate", "limit", "simplify", "factor", "expand", "det", "inverse", "evaluate"] as const;
export type Op = (typeof OPS)[number];

/** Pretty maths for reading: x^2 → x², * between a number and a letter dropped, sqrt → √, I → i. */
export function pretty(m: string): string {
  const sup: Record<string, string> = { "0": "⁰", "1": "¹", "2": "²", "3": "³", "4": "⁴", "5": "⁵", "6": "⁶", "7": "⁷", "8": "⁸", "9": "⁹", "-": "⁻" };
  return m
    .replace(/\^(-?\d+)(?![\d.(/])/g, (_, n: string) => [...n].map((c) => sup[c]).join(""))
    .replace(/(\d)\*([a-zA-Z(√])/g, "$1$2")
    .replace(/sqrt\(/g, "√(")
    .replace(/\bexp\(([^()]+)\)/g, "e^($1)")
    .replace(/\bI\b/g, "i")
    .replace(/\*/g, "·")
    .replace(/ - /g, " − ");
}

/** X-U1: "💡 I understood:" + the maths (several equations joined with " ; "). */
export const understoodMaths = (d: MathsDetail) => LTR(d.understood.map(pretty).join(" ; "));

/** The big answer line: "x = 10 , x = 15". */
export const answerMaths = (d: MathsDetail) => LTR(d.answer.map((a) => (d.req.op === "evaluate" ? group(pretty(a)) : pretty(a))).join(" , "));

/** A number result with thousands commas, like Ali writes money (Ali 2026-12-10: "61272" → "61,272"); only the
 *  whole part of numbers of 5+ digits, never the digits after the point. */
export const group = (m: string) => m.replace(/(?<![\d.,])\d{5,}(?!\d)/g, (n) => n.replace(/\B(?=(\d{3})+$)/g, ","));

/** The line under the answer: exact + how it was checked, or approximate in coral (X-U4). `warn` = coral. */
export function kindLine(lang: Lang, kind: string | undefined, checked: boolean | undefined, d: MathsDetail): { text: string; warn: boolean } {
  if (kind === "cant" || !d.answer.length) return { text: t(lang, "maths.cant"), warn: true };
  if (!checked) return { text: t(lang, "maths.unchecked"), warn: true };
  if (d.long_exact) return { text: t(lang, "maths.long"), warn: true };
  if (kind === "approximate") {
    if (typeof d.complex_count === "number") {
      const r = d.real_count ?? d.answer.length;
      const real = r === 1 ? t(lang, "maths.real1") : t(lang, "maths.realN", { n: localDigits(lang, String(r)) });
      return { text: t(lang, "maths.approx.counts", { real, complex: t(lang, "maths.complexN", { n: localDigits(lang, String(d.complex_count)) }) }), warn: true };
    }
    return { text: t(lang, "maths.approx.decimal"), warn: true };
  }
  const op = d.req.op === "integrate" && d.req.from != null && d.req.to != null ? "integrate_def" : ["factor", "expand"].includes(d.req.op) ? "simplify" : d.req.op;
  const how = (["solve", "diff", "integrate", "integrate_def", "limit", "det", "inverse", "simplify", "evaluate"] as const).includes(op as never) ? t(lang, ("maths.how." + op) as Key) : "";
  return { text: how ? `${t(lang, "maths.exact")} (${how})` : t(lang, "maths.exact"), warn: false };
}

/** X-U2: one step: its sentence, its maths, and ✓ (or a coral "not confirmed"). */
export function stepLine(lang: Lang, s: MathsStep): { say: string; math: string; ok: boolean } {
  const key = ("maths.step." + s.say) as Key;
  const say = t(lang, key);
  return { say: say === key ? s.say : say, math: LTR(pretty(s.math)), ok: s.ok };
}

export const stepsButton = (lang: Lang, n: number, open: boolean) => (open ? t(lang, "maths.steps.hide") : t(lang, "maths.steps.show", { n: localDigits(lang, String(n)) }));

/** X-U3: "1 2; 3 4" or "1,2\n3,4" → [["1","2"],["3","4"]]; null if rows differ or it's bigger than 8 × 8. */
export function parseMatrix(text: string): string[][] | null {
  const rows = text.replace(/[[\]]/g, "\n").split(/[\n;]+/).map((r) => r.trim()).filter(Boolean).map((r) => r.split(/[\s,،]+/).filter(Boolean)).filter((r) => r.length);
  if (!rows.length || rows.length > 8 || rows.some((r) => r.length !== rows[0].length || r.length > 8)) return null;
  return rows;
}
export const matrixText = (m: string[][]) => m.map((r) => r.join(" ")).join("\n");

/** The panel's fields from a request (Edit / Open in maths panel). */
export function panelFrom(req: MathsReq): { op: Op; expr: string; matrix: string; v: string; from: string; to: string; at: string } {
  const op = (OPS as readonly string[]).includes(req.op) ? (req.op as Op) : "solve";
  return { op, expr: req.exprs ? req.exprs.join(" ; ") : req.expr ?? "", matrix: req.matrix ? matrixText(req.matrix) : "", v: req.var ?? "", from: req.from ?? "", to: req.to ?? "", at: req.at ?? "" };
}

/** The panel's fields → the helper's request (several equations split on ";"). Error key if it can't be sent. */
export function panelRequest(f: { op: Op; expr: string; matrix: string; v: string; from: string; to: string; at: string }): MathsReq | { error: Key } {
  if (f.op === "det" || f.op === "inverse") {
    const m = parseMatrix(f.matrix);
    return m ? { op: f.op, matrix: m } : { error: "maths.panel.badMatrix" };
  }
  const expr = f.expr.trim();
  if (!expr) return { error: "maths.panel.expr" };
  const req: MathsReq = { op: f.op };
  const parts = expr.split(";").map((p) => p.trim()).filter(Boolean);
  if (f.op === "solve" && parts.length > 1) req.exprs = parts; else req.expr = expr;
  if (f.v.trim() && f.op !== "evaluate") req.var = f.v.trim();
  if (f.op === "integrate" && f.from.trim() && f.to.trim()) { req.from = f.from.trim(); req.to = f.to.trim(); }
  if (f.op === "limit") req.at = f.at.trim() || "0";
  return req;
}

/** "Ask the AI about this": the words put in the chat box (Ali presses Send himself). */
export function chatAsk(req: MathsReq): string {
  const what = req.matrix ? JSON.stringify(req.matrix) : req.exprs ? req.exprs.join(" ; ") : req.expr ?? "";
  const extra = req.op === "integrate" && req.from != null ? ` from ${req.from} to ${req.to}` : req.op === "limit" ? ` as ${req.var || "x"} → ${req.at}` : "";
  const verb: Record<string, string> = { solve: "Solve", diff: "Differentiate", integrate: "Integrate", limit: "Find the limit of", simplify: "Simplify", factor: "Factor", expand: "Expand", det: "Find the determinant of", inverse: "Find the inverse of", evaluate: "Work out" };
  return `${verb[req.op] ?? "Solve"}: ${what}${extra}`;
}
