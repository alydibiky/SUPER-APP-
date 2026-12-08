// DS2 / DS2a–c: the words on the Assistants screen, the "Using:" chip and the Save card. Pure functions,
// tested in tests/assistantsText.test.ts; the store and the pick itself are in Rust.
import { localDigits, t, type Key, type Lang } from "./i18n";
import type { CodeAsk } from "./chat";
import { THEMES } from "./assistants";

/** "Nile gold", "Site steel" … (an unknown look says "Nile gold", as the design engine does). */
export const themeName = (lang: Lang, theme: string) => t(lang, ("asst.theme." + ((THEMES as readonly string[]).includes(theme) ? theme : "nile")) as Key);

/** "Nile gold + your brand kit"; the brand look is the brand kit itself. */
export const lookLine = (lang: Lang, theme: string) => (theme === "brand" ? themeName(lang, theme) : t(lang, "asst.withBrand", { theme: themeName(lang, theme) }));

export const usedLine = (lang: Lang, n: number) => (n <= 0 ? t(lang, "asst.used0") : n === 1 ? t(lang, "asst.used1") : t(lang, "asst.usedN", { n: localDigits(lang, String(n)) }));

/** Ali's words typed in one box → the list: split at commas (English and Arabic), new lines, "·" and ";";
 *  spaces cleaned; empty and repeated ones (any capitals) left out. His own spelling is kept. */
export function splitWords(text: string): string[] {
  const seen = new Set<string>();
  return text.split(/[,،;؛·\n\r]+/).map((w) => w.replace(/\s+/g, " ").trim()).filter((w) => {
    const k = w.toLowerCase();
    if (!w || seen.has(k)) return false;
    seen.add(k);
    return true;
  });
}

/** Rust's short error code → a sentence ("secret:password" → the safety line). */
export function asstError(lang: Lang, code: string): string {
  const c = code.replace(/^Error:\s*/, "").split(":")[0];
  const known = ["exists", "name_empty", "name_long", "theme", "answers_long", "words_empty", "words_many", "word_long", "secret", "full", "not_found", "color", "font", "logo_type", "logo_big"];
  return t(lang, ("asst.err." + (known.includes(c) ? c : "other")) as Key);
}

/** The Save card's rows (DS2b) from the question Rust sent: [label, value]. */
export function cardRows(lang: Lang, a: CodeAsk): [string, string][] {
  const f = Object.fromEntries((a.facts ?? []).map(([k, v]) => [k, v]));
  return [
    [t(lang, "asst.name"), f.name ?? ""],
    [t(lang, "asst.look"), lookLine(lang, f.theme ?? "")],
    [t(lang, "asst.answers"), f.answers ?? ""],
    [t(lang, "asst.usedWhen"), (f.used_when ?? "").split(" · ").join(", ")],
  ];
}

/** The card's fields as an assistant (for "Change"). */
export function cardDraft(a: CodeAsk): { name: string; theme: string; answers: string; used_when: string[] } {
  const f = Object.fromEntries((a.facts ?? []).map(([k, v]) => [k, v]));
  return { name: f.name ?? "", theme: f.theme ?? "nile", answers: f.answers ?? "", used_when: (f.used_when ?? "").split(" · ").filter(Boolean) };
}

/** The little badge on each assistant: the brand's initials ("Adrighem and Aldibiki" → "A&A"), else the assistant's. */
export function initials(brand: string, name: string): string {
  const words = (brand || name).split(/\s+/).filter((w) => /^[\p{L}\p{N}]/u.test(w) && !["and", "of", "the", "&"].includes(w.toLowerCase()));
  if (!words.length) return "★";
  if (/\band\b|&/i.test(brand) && words.length >= 2) return `${[...words[0]][0]}&${[...words[1]][0]}`.toUpperCase();
  return words.slice(0, 2).map((w) => [...w][0]).join("").toUpperCase();
}
