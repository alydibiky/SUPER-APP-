// Every line the chat shows about the AI's own tools (X-AI maths, M-AI memory) and code's number check
// (AI1), from i18n, so both languages are tested together. The screen only draws these lines.
import type { CodeAsk, ToolCheck, ToolNote } from "./chat";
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
  if (n.tool === "calc") return t(lang, "tools.calc.working", { input: AUTO(short(n.input, 80)) });
  if (n.tool === "remember") return t(lang, "tools.remember.working");
  if (n.tool === "forget") return t(lang, "tools.forget.working", { what: AUTO(short(n.input, 60)) });
  if (n.tool === "recall") return t(lang, "tools.recall.working", { query: AUTO(short(n.input, 60)) });
  if (n.tool === "run_code") return t(lang, "tools.code.working", { purpose: AUTO(short(n.input)) });
  if (n.tool === "save_assistant") return t(lang, "tools.save_assistant.working");
  if (n.tool === "excel_folder") return t(lang, "tools.excel.working", { what: AUTO(short(n.input, 80)) });
  if (n.tool === "outside_tool") return t(lang, "mcp.working", { what: AUTO(short(n.input, 80)) });
  if (n.tool === "read_site") return t(lang, "site.reading", { site: AUTO(short(n.input, 60)) });
  if (n.tool === "site_act") return t(lang, "site.acting", { what: AUTO(short(n.input, 80)) });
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
  if (n.tool === "calc") {
    // Task 28: the exact answer from calc.py (units, Egypt working days, EGP money); an unknown one is said plainly
    if (!n.ok) return t(lang, n.output === "unknown" ? "tools.calc.unknown" : "tools.calc.failed", { input: AUTO(short(n.input, 80)) });
    return t(lang, "tools.calc.done", { output: AUTO(short(n.output, 200)) }) + " · " + t(lang, "tools.maths.checked");
  }
  if (n.tool === "remember") {
    const group = t(lang, ("tools.group." + (GROUPS.includes(n.group ?? "") ? n.group : "other")) as Key);
    if (n.output === "saved") return t(lang, "tools.remember.saved", { group, text: AUTO(short(n.input)) });
    if (n.output === "already") return t(lang, "tools.remember.already", { text: AUTO(short(n.input)) });
    if (n.output === "price_no") return t(lang, "facts.priceNo");
    const why = n.output.startsWith("refused:") ? n.output.slice(8) : "disk";
    if (SECRET.includes(why)) return t(lang, ("tools.remember.secret." + why) as Key);
    if (why === "full") return t(lang, "tools.remember.full", { n: localDigits(lang, "5,000") });
    return t(lang, "tools.remember.refused");
  }
  if (n.tool === "run_code") return codeDoneLine(lang, n);
  if (n.tool === "outside_tool") {
    // MC1: reading ran by itself; a change ran only after Ali's Allow; a refusal says why in plain words
    const what = AUTO(short(n.input, 80));
    if (n.output === "done") return t(lang, "mcp.done", { what });
    if (n.output === "refused:ali_said_no") return t(lang, "mcp.saidNo", { what });
    if (n.output.startsWith("refused:")) return t(lang, "mcp.refused", { what, why: n.output.slice(8).replace(/_/g, " ") });
    return t(lang, "mcp.failed", { what });
  }
  if (n.tool === "read_site") {
    // LC2: reading never asks; a sign-in page says so
    const site = AUTO(short(n.input, 60));
    if (n.ok) return t(lang, "site.read", { site });
    return t(lang, n.output === "signed_out" ? "site.signedOut" : "site.readFailed", { site });
  }
  if (n.tool === "site_act") {
    // LC3: what ran, honestly (done k of n / stopped at a step / waiting for Yes / refused)
    const what = AUTO(short(n.input, 80));
    if (n.output === "waiting") return t(lang, "site.waiting", { what });
    if (n.output === "refused:ali_said_no") return t(lang, "mcp.saidNo", { what });
    if (n.output.startsWith("refused:")) return t(lang, "site.refused", { what, why: n.output.slice(8).replace(/_/g, " ") });
    if (n.output === "failed" || !n.output) return t(lang, "mcp.failed", { what });
    return t(lang, "site.did", { what, result: AUTO(n.output) });
  }
  if (n.tool === "excel_folder") {
    // X2: the source lines (file › sheet › cell, each with Open) are drawn by the screen under this line
    if (!n.ok) return t(lang, "tools.excel.failed");
    const k = n.excel?.sources.length ?? 0;
    return k ? t(lang, "tools.excel.done", { n: localDigits(lang, String(k)) }) : t(lang, n.excel?.op === "list" ? "tools.excel.listed" : "tools.excel.none");
  }
  if (n.tool === "forget") {
    // M-U4: the facts were listed and Ali was asked; only his "Forget them" deletes (to the trash)
    const k = n.forgot?.length ?? 0;
    if (n.output === "forgot") return k === 1 ? t(lang, "facts.forgot1") : t(lang, "facts.forgot", { n: localDigits(lang, String(k)) });
    if (n.output === "kept") return t(lang, "facts.forgetKept");
    if (n.output === "none") return t(lang, "facts.forgetNone", { what: AUTO(short(n.input, 60)) });
    return t(lang, "tools.other.failed", { name: LTR(n.tool) });
  }
  if (n.tool === "save_assistant") {
    // DS2b: saved only after Ali's Save; Not now saves nothing
    if (n.output === "saved") return t(lang, "tools.save_assistant.saved", { name: AUTO(short(n.input, 60)) });
    if (n.output === "not_now") return t(lang, "tools.save_assistant.not_now");
    return t(lang, "tools.save_assistant.refused", { why: n.output.replace(/^refused:/, "") });
  }
  if (n.tool === "recall") {
    const k = Number(n.output) || 0;
    return t(lang, k ? "tools.recall.found" : "tools.recall.none", { query: AUTO(short(n.input, 60)), n: localDigits(lang, String(k)) });
  }
  return t(lang, n.ok ? "tools.other.done" : "tools.other.failed", { name: LTR(n.tool) });
}

/** C-U3: one line for a run in the locked box; the code and output sit behind "Show code + output". */
function codeDoneLine(lang: Lang, n: ToolNote): string {
  const purpose = AUTO(short(n.input));
  const tries = n.code?.tries ?? 1;
  const extra = (s: string) => (tries > 1 ? s + " · " + t(lang, "tools.code.try", { n: localDigits(lang, String(tries)) }) : s);
  if (n.output === "ok") return extra(t(lang, "tools.code.done", { purpose }));
  if (n.output.startsWith("saved:")) return extra(t(lang, "tools.code.saved", { purpose, n: localDigits(lang, n.output.slice(6)) }));
  if (n.output === "timed_out") return t(lang, "tools.code.timed_out", { purpose, n: localDigits(lang, String(tries)) });
  if (n.output === "failed") return t(lang, "tools.code.failed", { purpose, n: localDigits(lang, String(tries)) });
  if (n.output === "stopped") return t(lang, "tools.code.stopped");
  const why = n.output.startsWith("refused:") ? n.output.slice(8) : "code";
  return t(lang, (["internet", "file", "nobox", "empty", "skill"].includes(why) ? "tools.code.refused." + why : "tools.code.refused.code") as Key, { purpose });
}

/** C-U2: the question on the card, and its file lines. */
export function codeAskLine(lang: Lang, a: CodeAsk): string {
  if (a.why === "skill") return t(lang, "tools.code.ask.skill", { purpose: AUTO(short(a.purpose)) }); // SK-U4
  return a.why === "internet" ? t(lang, "tools.code.ask.internet", { purpose: AUTO(short(a.purpose)) }) : t(lang, "tools.code.ask.save", { n: localDigits(lang, String(a.files.length)) });
}
export const codeAskFiles = (a: CodeAsk) => a.files.map(([name, size]) => `${LTR(name)} · ${size < 1024 ? size + " B" : Math.round(size / 1024) + " KB"}`);

/** "Undo" is offered only for a fact that was newly saved in this answer and not undone yet. */
/** Folding like Claude (Ali 2026-12-10): when the answer is done its step lines fold into "✓ N steps", but a step whose
 *  result Ali reads or presses stays in sight: a made file, a maths card, his own file, Excel places with Open, code and
 *  its output, an Undo, and any step that went wrong. */
export const keepsInSight = (n: ToolNote) =>
  !n.ok || (n.tool === "make_file" && !!n.file && !!n.file.path) || (n.tool === "maths" && !!n.maths) || n.tool === "calc"
  || (n.tool === "own_file" && !!n.own) || n.tool === "excel_folder" || !!n.code || canUndo(n);
// The ONE rule for what stays outside the folded box (2026-12-10 merge of two versions: the main session's stepShown and
// the helper's keepsInSight; this keeps both lists: code + its output from the helper, calc from the main session).
export const canUndo = (n: ToolNote) => (n.tool === "save_assistant" && n.output === "saved" && !!n.group) || (n.tool === "remember" && n.output === "saved" && typeof n.memory_id === "number") || (n.tool === "forget" && n.output === "forgot" && (n.forgot?.length ?? 0) > 0);

/** Code's check of the answer's numbers against the tools' results (AI1). "" = nothing to show
 *  (an answer with no numbers in it, e.g. "I wrote the letter"). */
export function toolCheckLine(lang: Lang, c: ToolCheck): string {
  if (c.numbers === 0 && c.unknown.length === 0) return "";
  const list = c.unknown.map(LTR).join(lang === "ar" ? "، " : ", ");
  if (c.verdict === "ok" || c.unknown.length === 0) return c.numbers === 1 ? t(lang, "tools.check.ok1") : t(lang, "tools.check.ok", { n: localDigits(lang, String(c.numbers)) });
  // one number "isn't", several "aren't" (English only; the Arabic line reads right for both)
  const many = c.unknown.length > 1 && lang === "en";
  if (c.verdict === "fixed") return t(lang, many ? "tools.check.fixedN" : "tools.check.fixed", { list });
  if (c.verdict === "still_unknown") return t(lang, many ? "tools.check.stillN" : "tools.check.still", { list });
  if (c.verdict === "model_says_ok") return t(lang, many ? "tools.check.model_okN" : "tools.check.model_ok", { list });
  return t(lang, many ? "tools.check.uncheckedN" : "tools.check.unchecked", { list });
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

/** MC1: what an outside tool's step does, in plain words, for the Allow-once card. */
export function mcpKindWords(lang: Lang, kind: string): string {
  const k = ["write", "send", "deploy", "schema", "delete", "unknown"].includes(kind) ? kind : "unknown";
  return t(lang, ("mcp.kind." + k) as Key);
}
