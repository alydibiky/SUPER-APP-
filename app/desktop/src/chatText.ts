// The chat's state and every line it shows, in one place, from exact numbers. The screen only draws.
import type { ChatEvent, ChatRow, SavedTurn } from "./chat";
import { localDigits, t, type Key, type Lang } from "./i18n";
import { jobLabel } from "./modelsText";
import type { Job } from "./models";

export interface Turn {
  user: string; // exactly as Ali typed it
  answer: string;
  thinking: string;
  job?: string;
  sure?: boolean;
  model?: string;
  why?: string;
  unload: string[];
  loading: boolean;
  done?: { finish: string; first_ms: number | null; total_ms: number; load_ms: number };
  error?: { code: string; detail: string };
  /** The calculator could read it two ways and asks which one (never guesses). */
  ask?: { code: string; detail: string };
}

export const newTurn = (user: string): Turn => ({ user, answer: "", thinking: "", unload: [], loading: false });

/** One event changes the newest turn. Pure: the same events always give the same turn. */
export function apply(turn: Turn, e: ChatEvent): Turn {
  switch (e.kind) {
    case "plan": return { ...turn, job: e.job, sure: e.sure, model: e.model, why: e.why, unload: e.unload };
    case "loading": return { ...turn, loading: true, model: e.model };
    case "token": return { ...turn, loading: false, answer: turn.answer + e.text };
    case "ask": return { ...turn, loading: false, ask: { code: e.code, detail: e.detail } };
    case "thinking": return { ...turn, loading: false, thinking: turn.thinking + e.text };
    case "done": return { ...turn, loading: false, model: e.model, done: { finish: e.finish, first_ms: e.first_ms, total_ms: e.total_ms, load_ms: e.load_ms } };
    case "error": return { ...turn, loading: false, error: { code: e.code, detail: e.detail } };
  }
}

export const busy = (turn: Turn | undefined) => !!turn && !turn.done && !turn.error;

/** Seconds with one decimal: 245 ms → "0.2", 1 250 ms → "1.3". */
export function secs(ms: number): string {
  if (!Number.isFinite(ms) || ms < 0) return "0";
  return (Math.round(ms / 100) / 10).toFixed(1);
}

const JOBS = ["General", "EgyptianArabic", "Coding", "Search", "Photos", "SecondOpinion"];

/** Under each answer: which job, which model, and how fast. */
export function metaLine(lang: Lang, turn: Turn, names: Record<string, string>): string {
  if (!turn.model) return "";
  // Answered by code, not a model: say so plainly.
  if (turn.why?.startsWith("tool_")) {
    const key: Key = turn.model === "calendar" ? "chat.tool.date" : turn.why === "tool_rounded" ? "chat.tool.rounded" : "chat.tool.exact";
    const parts = [t(lang, key)];
    if (turn.done?.first_ms != null) parts.push(t(lang, "chat.first", { s: secs(turn.done.first_ms) }));
    return parts.join(" · ");
  }
  const model = names[turn.model] ?? turn.model;
  const job = turn.job && JOBS.includes(turn.job) ? jobLabel(lang, turn.job as Job) : turn.job ?? "";
  const parts = [t(lang, "chat.meta", { job, model })];
  if (turn.why === "manual") parts.push(t(lang, "chat.yourPick"));
  if (turn.done?.first_ms != null) parts.push(t(lang, "chat.first", { s: secs(turn.done.first_ms) }));
  if (turn.done && turn.done.load_ms > 0) parts.push(t(lang, "chat.loaded", { s: secs(turn.done.load_ms) }));
  if (turn.done?.finish === "stopped_by_you") parts.push(t(lang, "chat.stopped"));
  if (turn.done?.finish === "length") parts.push(t(lang, "chat.cut"));
  return parts.join(" · ");
}

export function loadingLine(lang: Lang, turn: Turn, names: Record<string, string>): string {
  const model = names[turn.model ?? ""] ?? turn.model ?? "";
  if (turn.unload.length) return t(lang, "chat.swapping", { model, list: turn.unload.map((u) => names[u] ?? u).join(lang === "ar" ? "، " : ", ") });
  return t(lang, "chat.loading", { model });
}

const ERR: Record<string, Key> = {
  engine_not_ready: "chat.err.engine_not_ready", busy: "chat.err.busy", empty: "chat.err.empty", nothing_downloaded: "chat.err.nothing_downloaded",
  nothing_fits: "chat.err.nothing_fits", manual_too_big: "chat.err.manual_too_big", load: "chat.err.load", engine: "chat.err.engine", in_stream: "chat.err.engine",
};

export const errorLine = (lang: Lang, code: string) => t(lang, ERR[code] ?? "chat.err.engine");

const DATE_ASK: Record<string, Key> = { two_digit_year: "chat.date.two_digit_year", impossible_date: "chat.date.impossible_date", out_of_range: "chat.date.out_of_range" };

/** Why code could not answer exactly: a date it can't be sure of, or a calculation with two meanings. */
export const askLine = (lang: Lang, code: string, detail: string) => t(lang, DATE_ASK[code] ?? "chat.ask", { detail });

/** A calculator answer in Arabic shows Arabic digits; the value itself is never changed. */
export function shownAnswer(lang: Lang, turn: Turn): string {
  if (lang === "ar" && (turn.why === "tool_exact" || turn.why === "tool_rounded" || turn.why === "tool_date")) return localDigits(lang, turn.answer);
  return turn.answer;
}

/** A saved turn back on screen, exactly as it was (Ali's words untouched). */
export function fromSaved(s: SavedTurn): Turn {
  return {
    user: s.user, answer: s.answer, thinking: s.thinking, job: s.job || undefined, sure: true, model: s.model || undefined, why: s.why || undefined,
    unload: [], loading: false,
    done: { finish: s.finish || "stop", first_ms: s.first_ms, total_ms: s.total_ms, load_ms: s.load_ms },
    ask: s.ask ? { code: s.ask[0], detail: s.ask[1] } : undefined,
  };
}

/** The chat list's title: the saved title, or "New chat" if it is somehow empty. */
export const rowTitle = (lang: Lang, r: ChatRow) => (r.title.trim() ? r.title : t(lang, "chat.new"));
