// Every line of L (Ali's OK L-U1–L-U5, 2026-12-06): the "📘 Used …" chip, the Corrections screen and its
// test results. Decided here so it is tested; the screens only draw them. Ali's words are kept as typed.
import type { Correction, CorrectionsView } from "./corrections";
import { localDigits, t, type Key, type Lang } from "./i18n";

const MON = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
const iso = (s: string) => "⁨" + s + "⁩";

/** "2 Dec" (the year only when it isn't this year). */
export function whenLine(lang: Lang, ms: number, now = Date.now()): string {
  const d = new Date(ms);
  const y = d.getFullYear() !== new Date(now).getFullYear() ? ` ${d.getFullYear()}` : "";
  return localDigits(lang, `${d.getDate()} ${MON[d.getMonth()]}${y}`);
}

/** L-U3 under an answer: "📘 Used 1 of your corrections" (+ the rewrite line when code made it rewrite). */
export function usedLines(lang: Lang, c: { used: [number, string][]; fixed: boolean } | undefined): string[] {
  if (!c) return [];
  const out: string[] = [];
  const n = c.used.length;
  if (n) out.push(n === 1 ? t(lang, "corr.used1") : t(lang, "corr.used", { n }));
  if (c.fixed) out.push(t(lang, "corr.fixed"));
  return out;
}

/** The small line under a correction on the screen: used how often, when saved. */
export function usageLine(lang: Lang, c: Correction, now = Date.now()): string {
  const used = c.used === 0 ? t(lang, "corr.used0") : c.used === 1 ? t(lang, "corr.used1x") : t(lang, "corr.usedN", { n: c.used });
  return [used, t(lang, "corr.made", { when: whenLine(lang, c.created_ms, now) })].join(" · ");
}

/** L-U4: the correction's test result: ✓ passed / ✗ failed (with what the AI said) / not run / not tested. */
export function checkLine(lang: Lang, c: Correction, now = Date.now()): { text: string; tone: "ok" | "bad" | "mute" } {
  if (!c.on) return { text: t(lang, "corr.offNote"), tone: "mute" };
  const when = whenLine(lang, c.check_ms, now);
  if (c.check === "pass") return { text: t(lang, "corr.check.pass", { when }), tone: "ok" };
  if (c.check === "fail") {
    const a = c.check_answer.split(/\s+/).filter(Boolean).join(" ");
    return { text: t(lang, "corr.check.fail", { when, answer: a.length > 140 ? a.slice(0, 139) + "…" : a }), tone: "bad" };
  }
  if (c.check === "no_answer") return { text: t(lang, "corr.check.no_answer", { when }), tone: "mute" };
  return { text: t(lang, "corr.check.none"), tone: "mute" };
}

/** Above the list: what the last test ran with, and whether an update means a new run is due. */
export function versionLines(lang: Lang, v: CorrectionsView): string[] {
  const out: string[] = [];
  if (v.checked_with) out.push(t(lang, "corr.checkedWith", { with: iso(v.checked_with) }));
  if (v.items.some((c) => c.on) && v.checked_with !== v.now_with) out.push(t(lang, "corr.newVersion"));
  return out;
}

/** "Test all again" asks first: how many questions, about how long (≈ 40 s each on the PX13, rounded up). */
export function recheckAsk(lang: Lang, v: CorrectionsView): string {
  const n = v.items.filter((c) => c.on).length;
  return n === 1 ? t(lang, "corr.checkAsk1") : t(lang, "corr.checkAsk", { n, m: Math.max(1, Math.ceil((n * 40) / 60)) });
}
export const recheckDone = (lang: Lang, r: [number, number, number]) => t(lang, "corr.checkDone", { pass: r[0], fail: r[1], none: r[2] });

export const countLine = (lang: Lang, n: number) => (n === 1 ? t(lang, "corr.count1") : t(lang, "corr.count", { n: localDigits(lang, String(n)) }));

/** A store error code → one plain line. */
export function corrError(lang: Lang, code: string): string {
  const c = String(code);
  if (c.startsWith("secret:")) return t(lang, "corr.err.secret");
  if (["empty", "long", "full", "not_found", "no_engine", "busy"].includes(c)) return t(lang, ("corr.err." + c) as Key);
  return t(lang, "corr.err.disk");
}
