// S (Ali's OK S-U1–S-U5, 2026-12-06): the Strength tests screen's lines, decided in one place.
import type { Strength } from "./claudeText";
import { t, type Key, type Lang } from "./i18n";
import { AREAS, type Area, type Cell, type Run, type StrengthView, type Table } from "./strength";

/** The mock-up's example table (S-U5): shown, and marked, until the first real run on this laptop. */
export const EXAMPLE: number[][] = [[100, 98, 91, 74, 41], [97, 93, 85, 70, 55], [100, 96, 90, 82, 66], [99, 94, 83, 61, 38], [100, 97, 92, 80, 63]];
export const EXAMPLE_WITHOUT_MATHS = 58;
export const WEAK_BELOW = 70;
export const STRONG_FROM = 90;

export const pct = (c: Cell | undefined): number | null => (c && c.total > 0 ? Math.round((c.right * 100) / c.total) : null);
export const areaName = (lang: Lang, a: Area | string) => t(lang, ("str.area." + a) as Key);
/** Green from 90 %, coral below 70 % (S-U2), plain in between. */
export const tone = (p: number | null): "ok" | "weak" | "" => (p == null ? "" : p < WEAK_BELOW ? "weak" : p >= STRONG_FROM ? "ok" : "");

/** The shares shown: the latest real run's "with tools" (or without), else the example numbers. */
export function shares(view: StrengthView | null, withTools = true): { rows: (number | null)[][]; example: boolean } {
  const r = view?.latest?.results[0];
  if (!r) return { rows: EXAMPLE.map((row) => [...row]), example: true };
  const tab = withTools ? r.with_tools : r.without_tools;
  return { rows: tab.cells.map((row) => row.map(pct)), example: false };
}

/** "Maths 5, Egyptian Arabic 5, Coding 4–5": the coral cells, consecutive levels joined. */
export function weakList(lang: Lang, rows: (number | null)[][]): string {
  const parts: string[] = [];
  rows.forEach((row, a) => {
    const lv = row.map((p, i) => (p != null && p < WEAK_BELOW ? i + 1 : 0)).filter(Boolean);
    if (!lv.length) return;
    const spans: string[] = [];
    let s = lv[0], e = lv[0];
    for (const l of [...lv.slice(1), -1]) { if (l === e + 1) { e = l; continue; } spans.push(s === e ? `${s}` : `${s}–${e}`); s = e = l; }
    parts.push(`${areaName(lang, AREAS[a])} ${spans.join(", ")}`);
  });
  return parts.join(", ");
}

export function weakLine(lang: Lang, rows: (number | null)[][]): string {
  const list = weakList(lang, rows);
  return list ? t(lang, "str.weak", { list }) : t(lang, "str.noneWeak");
}

const date = (lang: Lang, ms: number) => new Date(ms).toLocaleDateString(lang === "ar" ? "ar-EG" : "en-GB", { day: "numeric", month: "short", year: "numeric" });

/** The line under the title: example numbers, or when and how the shown results were made. */
export function subLine(lang: Lang, view: StrengthView | null, withTools: boolean): string {
  const how = t(lang, withTools ? "str.withTools" : "str.withoutTools");
  const r = view?.latest;
  if (!r) return t(lang, "str.subExample", { how });
  // a finished run asked every question twice (with and without tools); a stopped one, what it counted
  const asked = r.finished ? r.per_cell * 25 * 2 : cellsTotal(r.results[0]?.with_tools) + cellsTotal(r.results[0]?.without_tools);
  return t(lang, r.finished ? "str.subRun" : "str.subStopped", { how, date: date(lang, r.at_ms), n: asked });
}
const cellsTotal = (tab?: Table) => (tab ? tab.cells.flat().reduce((s, c) => s + c.total, 0) : 0);

/** "Without tools: 58 % maths" (S-U1 link), from the run or the example. */
export function withoutLine(lang: Lang, view: StrengthView | null): string {
  const r = view?.latest?.results[0];
  const all = r ? r.without_tools.cells[0].reduce((s, c) => ({ right: s.right + c.right, total: s.total + c.total }), { right: 0, total: 0 }) : null;
  const p = r ? pct(all!) : EXAMPLE_WITHOUT_MATHS;
  return t(lang, "str.withoutLink", { p: p ?? 0 });
}

export const progressLine = (lang: Lang, p: { done: number; total: number; model: string }, names: Record<string, string>) =>
  t(lang, p.model && p.model !== "auto" ? "str.runningModel" : "str.running", { done: p.done, total: p.total, model: names[p.model] ?? p.model });

const ERR: Record<string, Key> = { no_engine: "str.err.no_engine", no_models: "str.err.no_models", running: "str.err.running" };
export const strengthError = (lang: Lang, code: string) => t(lang, ERR[code] ?? "str.err.other");

/** S-U4: one model's row, "with · without" per area, all levels together. */
export function compareRow(r: Run["results"][number]): { area: Area; withP: number | null; withoutP: number | null }[] {
  const sum = (tab: Table, a: number) => tab.cells[a].reduce((s, c) => ({ right: s.right + c.right, total: s.total + c.total }), { right: 0, total: 0 });
  return AREAS.map((area, a) => ({ area, withP: pct(sum(r.with_tools, a)), withoutP: pct(sum(r.without_tools, a)) }));
}

// ---- Q-U1 + S-U2: which cell a chat question belongs to (a rough guess by code; it only decides whether
// the coral "Ask Claude?" line shows) ----
const CRANE = /\b(crane|cranes|rigging|sling|hook|load chart|radius|outrigger|counterweight|lift(ing)?|tonnes?|day rate|mobili[sz]ation)\b/i;
// Documents = a question about a document Ali gives (attached, pasted, "this quote"), not any mention of one
const DOC = /^read this|\b(attached|this (file|document|quote|invoice|contract|pdf))\b|الملف ده|المرفق|العرض ده|الفاتورة دي/i;
const CODE = /```|\bdef |\bprint\(|\bfor .* in |\bpython\b|\bcode\b|كود|برمجة/i;
const AR = /[؀-ۿ]/;

export function guessArea(text: string, job?: string): Area | null {
  if (job === "Coding" || CODE.test(text)) return "coding";
  if (DOC.test(text)) return "documents";
  // an Arabic question is the Egyptian Arabic area (its tests are Arabic crane and money questions too)
  if (job === "EgyptianArabic" || AR.test(text)) return "arabic";
  if (CRANE.test(text)) return "crane";
  if (/\d/.test(text) || /\b(solve|equation|percent)\b/i.test(text)) return "maths";
  return null;
}

const count = (text: string) => (text.replace(/[٠-٩]/g, "0").match(/\d+(?:[.,]\d+)?/g) ?? []).length;

/** 1 (easy) … 5 (very hard), from what the question asks for. */
export function guessLevel(area: Area, full: string): number {
  // a document's question is its last line (the words inside the document don't count)
  const text = area === "documents" ? full.trim().split("\n").pop() ?? full : full;
  const n = count(text);
  switch (area) {
    case "maths":
      if (/system|simultaneous|and y\b|نظام|معادلتين/i.test(text)) return 5;
      if (/solve|equation|\bx\b|معادلة/i.test(text)) return 4;
      if (/%|٪|percent|vat|tax|discount/i.test(text)) return 3;
      return /[×*x]|times|multiply/i.test(text) && !/\+/.test(text) ? 2 : n > 2 ? 3 : 1;
    case "arabic":
      if (/ضريبة|ضريبه/.test(text)) return 5;
      if (/يوم\s+\S+\s+وخلص|من يوم|لحد يوم|بين يوم/.test(text)) return 4;
      if (/خصم|٪|%/.test(text)) return 3;
      if (/أيام|ايام|يوم|في اليوم|×|ضرب/.test(text)) return 2;
      return 1;
    case "documents":
      if (/vat|tax|ضريبة|with .*%/i.test(text)) return 5;
      if (/total|sum|إجمالي|الاجمالي|مجموع/i.test(text)) return 4;
      if (/how many|days|كام يوم|عدد/i.test(text)) return 3;
      if (/number|no\.|رقم/i.test(text)) return 2;
      return 1;
    case "coding":
      if (/pow\(|\bmod\b|modulo/i.test(text)) return 5;
      if (/\bdef\b|recurs/i.test(text)) return 4;
      if (/sum\(| if |comprehension/i.test(text)) return 3;
      if (/\bfor\b|\bwhile\b/i.test(text)) return 2;
      return 1;
    case "crane":
      if (/sling|leg|angle|°|زاوية/i.test(text)) return 5;
      if (/load chart|straight line|interpolat|between them/i.test(text)) return 4;
      if (/day rate|mobili|days|أيام/i.test(text)) return 3;
      if (/utili[sz]ation|%|capacity/i.test(text)) return 2;
      return 1;
  }
}

/** The real strength for this question (null without a real run, or when no area fits: never the example). */
export function strengthFor(lang: Lang, view: StrengthView | null, text: string, job?: string): Strength | null {
  const r = view?.latest?.results[0];
  const area = guessArea(text, job);
  if (!r || !area) return null;
  const level = guessLevel(area, text);
  const p = pct(r.with_tools.cells[AREAS.indexOf(area)][level - 1]);
  return p == null ? null : { kind: areaName(lang, area), level, pct: p };
}
