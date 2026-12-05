// Every line of the file card and the money check (F-U1–U4, Ali's word 2026-12-05), decided here so it
// is tested; the screen only draws them. File names are isolated so Arabic names can't flip the line.
import type { CodeAsk, FileDetail, ToolNote } from "./chat";
import { localDigits, t, type Key, type Lang } from "./i18n";

const LTR = (s: string) => "⁨" + s + "⁩";

/** The icon square: its letters and colour (Office's own colours, as on the approved page). */
export function fileIcon(kind: string): { text: string; color: string } {
  const c: Record<string, string> = { xlsx: "#1d6f42", docx: "#2b579a", pptx: "#c43e1c", pdf: "#b30b00" };
  return { text: kind.toUpperCase().slice(0, 4), color: c[kind] ?? "#4f6467" };
}

/** The line under the file name: formulas, Arabic, template, try. `warn` = coral. */
export function fileInfo(lang: Lang, f: FileDetail): { text: string; warn: boolean } {
  const d = (n: number) => localDigits(lang, String(n));
  const parts: string[] = [];
  const bad = f.failed.length;
  if (bad) parts.push(t(lang, "files.info.someFailed", { ok: d(f.formulas_ok), n: d(f.formulas), bad: d(bad) }));
  else if (f.formulas === 1) parts.push(t(lang, "files.info.formula1"));
  else if (f.formulas > 1) parts.push(t(lang, "files.info.formulas", { n: d(f.formulas) }));
  else if (f.kind === "xlsx") parts.push(t(lang, "files.info.noFormulas"));
  if (f.rtl) parts.push(t(lang, "files.info.rtl"));
  if (f.template) parts.push(t(lang, "files.info.template", { name: LTR(f.template) }));
  if (f.tries > 1) parts.push(t(lang, "files.info.try", { n: d(f.tries) }));
  return { text: parts.join(" · "), warn: bad > 0 };
}

/** The tool line when no card is shown (refused, failed formulas sent back, Edit tapped). */
export function fileLine(lang: Lang, n: ToolNote): string {
  const o = n.output;
  if (o === "formulas_failed") return t(lang, "files.formulasFailed", { n: localDigits(lang, String(n.file?.failed.length ?? 0)), t: localDigits(lang, String(n.file?.tries ?? 1)) });
  if (o === "stopped") return t(lang, "files.stopped");
  if (o === "money_no") return t(lang, "files.moneyNo");
  const why = o.startsWith("refused:") ? o.slice(8) : o;
  if (why === "arabic_pdf" || why === "template") return t(lang, ("files.refused." + why) as Key);
  return t(lang, "files.refused.other", { why });
}

/** A card is shown for a saved file. */
export const hasCard = (n: ToolNote) => n.tool === "make_file" && n.ok && !!n.file && !!n.file.path;

export const fileWorking = (lang: Lang, n: ToolNote) => t(lang, "files.working", { name: LTR(n.input || "…") });

/** F-U3: the money card's lines, [label, value]; the file name for its sub line. */
export const moneyAskLines = (a: CodeAsk) => (a.money ?? []).map(([label, value]) => [LTR(label), LTR(value)] as [string, string]);
export const moneyAskSub = (lang: Lang, a: CodeAsk) => t(lang, "files.ask.sub", { name: LTR(a.purpose) });
