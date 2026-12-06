// DOC-U5 (Ali's OK U1–U8): the lines for your own files — chips, the "Use these" card, the result cards.
// Pure functions (tested in tests/ownText.test.ts); the numbers come from Rust/Python, never worked out here.
import type { AttachView } from "./attach";
import type { CodeAsk, ToolNote } from "./chat";
import { sizeText } from "./chatText";
import { localDigits, t, type Key, type Lang } from "./i18n";

const ISO = (s: string) => "⁨" + s + "⁩"; // a name keeps its own direction inside a line
const short = (s: string, n = 120) => (Array.from(s).length > n ? Array.from(s).slice(0, n - 1).join("") + "…" : s);
const KINDS = ["pdf", "docx", "xlsx", "pptx", "csv", "text", "image", "other"];
const d = (lang: Lang, n: number) => localDigits(lang, n.toLocaleString("en-US"));

/** "12 PDFs", "1 Word file", "8 pictures". */
export function kindCount(lang: Lang, kind: string, n: number): string {
  const k = KINDS.includes(kind) ? kind : "other";
  return d(lang, n) + " " + t(lang, ("attach.k." + k + (n === 1 ? "" : "s")) as Key);
}

export const pagesText = (lang: Lang, n: number) => (n === 1 ? t(lang, "attach.pages1") : t(lang, "attach.pages", { n: d(lang, n) }));

/** U2: one chip's line. A folder: "📁 Invoices Nov · 12 PDFs · 17 pages"; a file: "Terms.pdf · 2 pages". */
export function chipLine(lang: Lang, c: AttachView): string {
  const parts = [c.kind === "folder" ? "📁 " + ISO(c.name) : ISO(c.name)];
  if (c.kind === "folder") {
    const counts = (c.counts ?? []).slice(0, 3).map(([k, n]) => kindCount(lang, k, n));
    if ((c.counts ?? []).length > 3) counts.push("…");
    if (counts.length) parts.push(counts.join(", "));
  }
  if ((c.pages ?? 0) > 0) parts.push(pagesText(lang, c.pages!));
  if (c.more) parts.push(t(lang, "attach.more"));
  return parts.join(" · ");
}

/** The coloured tag on a chip: PDF, DOCX, … (a folder has its own icon). */
export const chipTag = (kind: string) => (kind === "image" ? "IMG" : kind === "other" ? "FILE" : kind === "text" ? "TXT" : kind.toUpperCase().slice(0, 4));

/** U3: what the app can do with each type (the table under the 📎 menu). */
export const typeLines = (lang: Lang) => ["pdf", "docx", "xlsx", "pptx", "text", "image", "other"].map((k) => t(lang, ("attach.t." + k) as Key));

/** U5: the "I found these, use them?" card. */
export function useFilesAsk(lang: Lang, a: CodeAsk): { title: string; files: string[]; yes: string } {
  const n = a.files.length;
  return {
    title: t(lang, "own.ask.title"),
    files: a.files.map(([name, size]) => ISO(name) + " · " + sizeText(lang, size)),
    yes: n === 1 ? t(lang, "own.ask.yes1") : t(lang, "own.ask.yes", { n: d(lang, n) }),
  };
}

/** The working line and the done line for a job without a card (read, refused). */
export const ownWorking = (lang: Lang, n: ToolNote) => t(lang, "own.working", { input: ISO(short(n.input)) });
const REFUSED = ["not_given", "not_allowed", "no_file", "locked", "check_failed", "pages", "not_supported", "too_big", "slow"];
export function ownDone(lang: Lang, n: ToolNote): string {
  if (n.ok && n.output === "read") return t(lang, "own.read", { input: ISO(short(n.input)) });
  const why = n.output.startsWith("refused:") ? n.output.slice(8) : "failed";
  if (REFUSED.includes(why)) return t(lang, ("own.r." + why) as Key);
  return t(lang, "own.r.other", { why: ISO(why || "failed") });
}

/** U8: the lines under a result: what was made, and what code checked. All numbers come from Python. */
export function ownLines(lang: Lang, o: NonNullable<ToolNote["own"]>): { info: string; check: string } {
  const made = o.made.length;
  const from = o.from.length;
  const total = o.made.reduce((s, m) => s + m.pages, 0);
  const kept = from > 1 ? t(lang, "own.unchangedN", { n: d(lang, from) }) : t(lang, "own.unchanged1");
  if (o.op === "replace") {
    const list = o.changes.map(([a, b, c]) => `“${ISO(a)}” → “${ISO(b)}”` + (c > 1 ? ` ×${d(lang, c)}` : "")).join(", ");
    const n = o.changes.reduce((s, c) => s + c[2], 0);
    return { info: [t(lang, "own.newCopy"), n === 1 ? t(lang, "own.changes1", { list }) : t(lang, "own.changes", { n: d(lang, n), list }), kept].join(" · "), check: t(lang, "own.changesCheck") };
  }
  if (o.op === "fill") {
    const all = o.filled.length + o.left_empty.length;
    const list = o.filled.map(([k, v]) => `${ISO(k)} = ${ISO(v)}`).join(" · ");
    const parts = [t(lang, "own.newCopy"), t(lang, "own.filled", { n: d(lang, o.filled.length), all: d(lang, all), list })];
    if (o.left_empty.length) parts.push(t(lang, "own.leftEmpty", { list: o.left_empty.map(ISO).join(", ") }));
    return { info: parts.join(" · "), check: t(lang, "own.fillCheck") };
  }
  // merge / split / pages: the page counts must add up (they come from the real files)
  const parts: string[] = [made > 1 ? t(lang, "own.newCopies", { n: d(lang, made) }) : t(lang, "own.newCopy")];
  if (total > 0 && o.op === "split") parts.push(t(lang, "own.pagesSum", { sum: o.made.map((m) => d(lang, m.pages)).join(" + "), total: d(lang, total) }));
  else if (total > 0 && o.op === "merge" && from > 1) parts.push(t(lang, "own.pagesFrom", { total: d(lang, total), n: d(lang, from), parts: o.from.map((f) => d(lang, f[1])).join("+") }));
  else if (total > 0) parts.push(pagesText(lang, total));
  parts.push(kept);
  return { info: parts.join(" · "), check: o.made.some((m) => m.kind === "pdf") ? t(lang, "own.pagesCheck") : "" };
}

/** A made file's own line: "Fleet brochure (part 1).pdf · 4 pages". */
export const madeLine = (lang: Lang, m: { name: string; pages: number }) => ISO(m.name) + (m.pages > 0 ? " · " + pagesText(lang, m.pages) : "");

/** Do the page counts add up? (shown only when they do; a mismatch is a bug the test generator would catch) */
export function pagesAddUp(o: NonNullable<ToolNote["own"]>): boolean {
  const made = o.made.reduce((s, m) => s + m.pages, 0);
  const from = o.from.reduce((s, f) => s + f[1], 0);
  return o.op === "pages" || o.op === "split" ? true : made === from;
}
