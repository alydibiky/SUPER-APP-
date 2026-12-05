// Every line of the Memory screen and the memory asks in the chat (M-U1–U5, Ali's word 2026-12-05),
// decided here so it is tested; the screens only draw them. Facts are Ali's own words: kept as typed.
import type { CodeAsk } from "./chat";
import type { Fact } from "./memory";
import { GROUPS } from "./memory";
import { localDigits, t, type Key, type Lang } from "./i18n";

const MON = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

export const groupName = (lang: Lang, g: string) => t(lang, ("facts.g." + ((GROUPS as readonly string[]).includes(g) ? g : "other")) as Key);

/** "from chat · 2 Dec" / "you added · 28 Nov" (the year only when it isn't this year). */
export function sourceLine(lang: Lang, f: Fact, now = Date.now()): string {
  const d = new Date(f.updated_ms);
  const y = d.getFullYear() !== new Date(now).getFullYear() ? ` ${d.getFullYear()}` : "";
  const when = localDigits(lang, `${d.getDate()} ${MON[d.getMonth()]}${y}`);
  const edited = f.updated_ms > f.created_ms ? t(lang, "facts.edited") : "";
  return t(lang, f.source === "ali" ? "facts.src.ali" : "facts.src.chat", { when }) + edited;
}

/** Facts in the screen's order: groups as listed (prices first), newest first inside a group. */
export function grouped(facts: Fact[]): [string, Fact[]][] {
  const out: [string, Fact[]][] = [];
  for (const g of GROUPS) {
    const f = facts.filter((x) => (g === "other" ? !(GROUPS as readonly string[]).includes(x.group) || x.group === "other" : x.group === g));
    if (f.length) out.push([g, [...f].sort((a, b) => b.updated_ms - a.updated_ms || b.id - a.id)]);
  }
  return out;
}

/** The count line under the list: "37 things remembered · stored only on this laptop". */
export const countLine = (lang: Lang, n: number) => t(lang, n === 1 ? "facts.count1" : "facts.count", { n: localDigits(lang, String(n)) });

/** A store error code → one plain line. */
export function memError(lang: Lang, code: string): string {
  const c = String(code);
  if (c.startsWith("secret:")) return t(lang, "facts.err.secret");
  if (["empty", "long", "same", "full", "not_found"].includes(c)) return t(lang, ("facts.err." + c) as Key);
  return t(lang, "facts.err.disk");
}

/** M-U2 / M-U4 cards in the chat: [title, the facts]. */
export function memAsk(lang: Lang, a: CodeAsk): { title: string; lines: string[]; yes: string; no: string } {
  const lines = (a.facts ?? []).map(([, text]) => text);
  if (a.why === "price") return { title: t(lang, "facts.ask.price"), lines, yes: t(lang, "facts.ask.remember"), no: t(lang, "facts.ask.no") };
  return { title: t(lang, lines.length === 1 ? "facts.ask.forget1" : "facts.ask.forget", { n: localDigits(lang, String(lines.length)), what: "⁨" + a.purpose + "⁩" }), lines, yes: t(lang, "facts.ask.delete"), no: t(lang, "facts.ask.keep") };
}
export const isMemAsk = (a: CodeAsk) => a.why === "price" || a.why === "forget";
