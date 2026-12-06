// Every line of the file card and the money check (F-U1–U4, Ali's word 2026-12-05), decided here so it
// is tested; the screen only draws them. File names are isolated so Arabic names can't flip the line.
import type { CodeAsk, DesignView, FileDetail, ToolNote } from "./chat";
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
  if (f.paper) parts.push(t(lang, "files.info.look", { name: LTR(f.paper) }));
  if (f.template) parts.push(t(lang, "files.info.template", { name: LTR(f.template) }));
  if (f.tries > 1) parts.push(t(lang, "files.info.try", { n: d(f.tries) }));
  return { text: parts.join(" · "), warn: bad > 0 };
}

/** The tool line when no card is shown (refused, failed formulas sent back, Edit tapped). */
export function fileLine(lang: Lang, n: ToolNote): string {
  const o = n.output;
  if (o === "pages_failed") return t(lang, (n.file?.problems?.length === 1 ? "files.pagesFailed1" : "files.pagesFailed"), { n: localDigits(lang, String(n.file?.problems?.length ?? 0)), t: localDigits(lang, String(n.file?.tries ?? 1)) });
  if (o === "design_failed") {
    const n2 = n.file?.design?.problems.length ?? 0;
    return t(lang, "files.designFailed", { score: localDigits(lang, String(n.file?.design?.score ?? 0)), n: localDigits(lang, String(n2)), t: localDigits(lang, String(n.file?.tries ?? 1)) });
  }
  if (o === "formulas_failed") return t(lang, "files.formulasFailed", { n: localDigits(lang, String(n.file?.failed.length ?? 0)), t: localDigits(lang, String(n.file?.tries ?? 1)) });
  if (o === "stopped") return t(lang, "files.stopped");
  if (o === "money_no") return t(lang, "files.moneyNo");
  if (o === "looks_stopped") return t(lang, "files.looksStopped");
  const why = o.startsWith("refused:") ? o.slice(8) : o;
  if (why === "arabic_pdf" || why === "template") return t(lang, ("files.refused." + why) as Key);
  if (why.startsWith("pdf_engine")) return t(lang, "files.refused.pdf_engine");
  return t(lang, "files.refused.other", { why });
}

/** A card is shown for a saved file. */
export const hasCard = (n: ToolNote) => n.tool === "make_file" && n.ok && !!n.file && !!n.file.path;

export const fileWorking = (lang: Lang, n: ToolNote) => t(lang, "files.working", { name: LTR(n.input || "…") });

/** F-U3: the money card's lines, [label, value]; the file name for its sub line. */
export const moneyAskLines = (a: CodeAsk) => (a.money ?? []).map(([label, value]) => [LTR(label), LTR(value)] as [string, string]);
export const moneyAskSub = (lang: Lang, a: CodeAsk) => t(lang, "files.ask.sub", { name: LTR(a.purpose) });

/** DOC-U2/U3: one problem found on the made pages, in plain words. */
/** DS5: what the design check found, in plain words ([slide, what, detail]). */
export const DESIGN_WHATS = ["too_much_text", "too_many_words", "too_many", "overlap", "margin", "contrast", "same_layout", "fonts", "chart_numbers", "chart_not_number", "chart_empty", "table_too_long"] as const;
export function designProblem(lang: Lang, [slide, what, detail]: [string, string, string]): string {
  const s = localDigits(lang, slide);
  const known = (DESIGN_WHATS as readonly string[]).includes(what);
  if (what === "missing") return t(lang, "files.page.missing", { w: LTR(detail) });
  if (!known) return t(lang, "files.design.other", { what: LTR(what), s });
  return t(lang, `files.design.${what}` as Key, { s, d: LTR(detail) });
}

/** DS5: "✓ Design check 96/100 · Nile gold", or coral when the deck was saved below the mark after 3 tries. */
export function designLine(lang: Lang, d: DesignView): { text: string; warn: boolean } {
  const score = localDigits(lang, String(d.score));
  if (!d.pass) return { text: t(lang, "files.design.low", { score }), warn: true };
  const small = d.problems.length;
  return { text: t(lang, small ? (small === 1 ? "files.design.ok1" : "files.design.okn") : "files.design.ok", { score, theme: d.theme, n: localDigits(lang, String(small)) }), warn: false };
}

export function pageProblem(lang: Lang, [page, what, detail]: [string, string, string]): string {
  if ((DESIGN_WHATS as readonly string[]).includes(what)) return designProblem(lang, [page, what, detail]);
  const p = localDigits(lang, page);
  if (what === "missing") return t(lang, "files.page.missing", { w: LTR(detail) });
  if (what === "edge") return t(lang, "files.page.edge", { p });
  if (what === "empty") return t(lang, "files.page.empty", { p });
  return t(lang, "files.page.other", { what: LTR(what) });
}

/** DOC-U2/U3: what code checked on the pages (✓ line), or that problems are left (coral). Null when the
 *  file has no pages read back (Excel, or Word/PowerPoint until the drawing engine is there). */
export function pageCheck(lang: Lang, f: FileDetail): { text: string; warn: boolean } | null {
  if (!f.pages) return null;
  const n = localDigits(lang, String(f.pages));
  const left = f.problems ?? [];
  if (left.length) return { text: t(lang, left.length === 1 ? "files.pages.left1" : "files.pages.left", { n: localDigits(lang, String(left.length)) }), warn: true };
  return { text: t(lang, f.pages === 1 ? "files.pages.ok1" : "files.pages.ok", { n }), warn: false };
}

/** "✎ Fixed before showing you: …" — what earlier tries got wrong (at most 3 named). */
export function pageFixed(lang: Lang, f: FileDetail): string {
  const fx = f.fixed ?? [];
  if (!fx.length) return "";
  const named = fx.slice(0, 3).map((x) => pageProblem(lang, x)).join("; ");
  const more = fx.length > 3 ? " " + t(lang, "files.fixed.more", { n: localDigits(lang, String(fx.length - 3)) }) : "";
  return t(lang, "files.fixed", { what: named }) + more;
}
