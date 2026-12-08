// DS3/DS3b: the words and the answers of the "3 looks" card. Pure functions, tested in
// tests/looksText.test.ts; which looks are shown, and what a mix is, are decided in design.py, and Rust
// checks every answer against what was on the screen.
import { t, type Key, type Lang } from "./i18n";
import type { LookView } from "./chat";
import { THEMES } from "./assistants";

/** The part of a look that gives the colours ("nile+steel" → nile). */
export const colourPart = (look: string) => look.split("+")[0];
/** The part that gives the style; the brand kit and the AI's colours have the plain style (design.py). */
export const stylePart = (look: string) => { const s = look.split("+").pop() ?? ""; return s === "brand" || s === "custom" ? "plain" : s; };

/** A part's name: "Nile gold", "Your brand", "The AI's colours". */
export function partName(lang: Lang, part: string): string {
  if (part === "custom") return t(lang, "looks.custom");
  return t(lang, ("asst.theme." + ((THEMES as readonly string[]).includes(part) ? part : "nile")) as Key);
}

/** The choices of the Mix row: colours from any look on the screen (not the AI's one-off colours), style
 *  from any look on the screen. Each list holds [part, name], no repeats, in the screen's order. */
export function mixChoices(lang: Lang, looks: LookView[]): { colours: [string, string][]; styles: [string, string][] } {
  const uniq = (xs: string[]) => [...new Set(xs)];
  const colours = uniq(looks.map((l) => colourPart(l.look))).filter((p) => p !== "custom");
  const styles = uniq(looks.map((l) => stylePart(l.look)));
  return { colours: colours.map((p) => [p, partName(lang, p)]), styles: styles.map((p) => [p, partName(lang, p)]) };
}

/** Mix is offered only when it can make something new: at least one colour and two different results. */
export function canMix(looks: LookView[]): boolean {
  const c = new Set(looks.map((l) => colourPart(l.look)).filter((p) => p !== "custom"));
  const s = new Set(looks.map((l) => stylePart(l.look)));
  return c.size > 0 && c.size * s.size > 1;
}

export const useAnswer = (look: string) => `use:${look}`;
export const mixAnswer = (colours: string, style: string) => `mix:${colours}+${style}`;
/** The look a mix makes, as Rust names it (the same look's colours and style = that look). */
export const mixedLook = (colours: string, style: string) => (colours === style ? colours : `${colours}+${style}`);

/** "1 · Nile gold" (the label comes from the design engine; the AI's colours get their own name). */
export const lookTitle = (lang: Lang, i: number, l: LookView) => `${i + 1} · ${l.look === "custom" ? t(lang, "looks.custom") : l.label}`;
