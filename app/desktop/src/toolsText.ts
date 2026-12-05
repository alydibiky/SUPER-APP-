// Every line the chat shows about the AI's own tools (X-AI maths, M-AI memory) and code's number check
// (AI1), from i18n, so both languages are tested together. The screen only draws these lines.
import type { ToolCheck, ToolNote } from "./chat";
import { localDigits, t, type Key, type Lang } from "./i18n";

// maths, names and Ali's own words are isolated, so Arabic around them can't flip them
const LTR = (s: string) => "\u2068" + s + "\u2069";
const AUTO = LTR;
const GROUPS = ["prices", "clients", "companies", "people", "preferences", "other"];
const SECRET = ["password", "key", "card"];
const short = (s: string, n = 120) => (Array.from(s).length > n ? Array.from(s).slice(0, n).join("") + "…" : s);

/** Each answer ("x = 10") stays on one line on a narrow screen; the answers can still wrap between them. */
const keepTogether = (out: string) => out.split(" ; ").map((a) => a.replace(/ /g, "\u00a0")).join(" ; ");

/** "Working" line while the tool runs (phase "call"). */
export function toolWorkingLine(lang: Lang, n: ToolNote): string {
  if (n.tool === "maths") return t(lang, "tools.maths.working", { input: LTR(short(n.input)) });
  if (n.tool === "remember") return t(lang, "tools.remember.working");
  if (n.tool === "recall") return t(lang, "tools.recall.working", { query: AUTO(short(n.input, 60)) });
  return t(lang, "tools.other.working", { name: LTR(n.tool) });
}

/** The line after the tool ran. */
export function toolDoneLine(lang: Lang, n: ToolNote): string {
  if (n.tool === "maths") {
    if (!n.ok) return t(lang, "tools.maths.failed", { input: LTR(short(n.input)) });
    const line = t(lang, "tools.maths.done", { input: LTR(short(n.input)), output: LTR(keepTogether(short(n.output, 200))) });
    const tags = [n.checked ? t(lang, "tools.maths.checked") : "", n.kind === "approximate" ? t(lang, "tools.maths.approx") : ""].filter(Boolean);
    return tags.length ? line + " · " + tags.join(" · ") : line;
  }
  if (n.tool === "remember") {
    const group = t(lang, ("tools.group." + (GROUPS.includes(n.group ?? "") ? n.group : "other")) as Key);
    if (n.output === "saved") return t(lang, "tools.remember.saved", { group, text: AUTO(short(n.input)) });
    if (n.output === "already") return t(lang, "tools.remember.already", { text: AUTO(short(n.input)) });
    const why = n.output.startsWith("refused:") ? n.output.slice(8) : "disk";
    if (SECRET.includes(why)) return t(lang, ("tools.remember.secret." + why) as Key);
    if (why === "full") return t(lang, "tools.remember.full", { n: localDigits(lang, "5,000") });
    return t(lang, "tools.remember.refused");
  }
  if (n.tool === "recall") {
    const k = Number(n.output) || 0;
    return t(lang, k ? "tools.recall.found" : "tools.recall.none", { query: AUTO(short(n.input, 60)), n: localDigits(lang, String(k)) });
  }
  return t(lang, n.ok ? "tools.other.done" : "tools.other.failed", { name: LTR(n.tool) });
}

/** "Undo" is offered only for a fact that was newly saved in this answer and not undone yet. */
export const canUndo = (n: ToolNote) => n.tool === "remember" && n.output === "saved" && typeof n.memory_id === "number";

/** Code's check of the answer's numbers against the tools' results (AI1). */
export function toolCheckLine(lang: Lang, c: ToolCheck): string {
  const list = c.unknown.map(LTR).join(lang === "ar" ? "، " : ", ");
  if (c.verdict === "ok" || c.unknown.length === 0) return t(lang, "tools.check.ok", { n: localDigits(lang, String(c.numbers)) });
  if (c.verdict === "fixed") return t(lang, "tools.check.fixed", { list });
  if (c.verdict === "still_unknown") return t(lang, "tools.check.still", { list });
  if (c.verdict === "model_says_ok") return t(lang, "tools.check.model_ok", { list });
  return t(lang, "tools.check.unchecked", { list });
}

/** Is this line a warning (amber) rather than a pass (green)? */
export const checkWarns = (c: ToolCheck) => c.unknown.length > 0 && c.verdict !== "fixed";

/** One tool event into the turn's list: "call" adds a working line, "done" replaces it. Pure. */
export function addToolEvent(list: { note: ToolNote; done: boolean }[] | undefined, phase: string, note: ToolNote) {
  const l = [...(list ?? [])];
  if (phase === "call") return [...l, { note, done: false }];
  const i = l.findIndex((x) => !x.done && x.note.tool === note.tool);
  if (i >= 0) l[i] = { note, done: true };
  else l.push({ note, done: true });
  return l;
}
