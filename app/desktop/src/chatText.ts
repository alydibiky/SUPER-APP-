// The chat's state and every line it shows, in one place, from exact numbers. The screen only draws.
import type { ChatEvent, ChatRow, CheckedNum, SavedFrom, SavedTurn, Source } from "./chat";
import { localDigits, t, type Key, type Lang } from "./i18n";
import { jobLabel } from "./modelsText";
import type { Job } from "./models";

export interface Turn {
  user: string; // exactly as Ali typed it
  /** R2: Ali's tap on the depth row for this question (kept when he answers the web card or searches again). */
  depthPick?: "speed" | "balanced" | "deep";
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
  /** The question needs the internet and the app asks first (cards A and C). The turn waits for Ali. */
  webAsk?: { reason: string; understood: string; queries: string[]; clean: string[]; private: string[] };
  /** S1: what the model understood Ali wants (one line), and where it looks (local | search | weather | rate). */
  understood?: { text: string; route: string; deep: boolean };
  /** The web search behind this answer: the exact lines sent, when, each step, the sources, the number
   * check, or why it failed. */
  web?: {
    query: string; reason?: string; at?: string; sources?: Source[]; failed?: string; steps?: [string, string][]; checked?: CheckedNum[];
    /** R2: how deep (speed | balanced | deep), whether Ali picked it, and the most rounds it may take. */
    depth?: string; picked?: boolean; rounds?: number;
    /** R6: what came from (or went into) the notebook on this laptop. */
    saved?: SavedFrom;
  };
}

export const newTurn = (user: string, depthPick?: Turn["depthPick"]): Turn => ({ user, depthPick, answer: "", thinking: "", unload: [], loading: false });

/** Options when a turn runs again (Ali answered the web card, or "Search again now"): his depth pick
 *  for that question is kept. Found by the R7 screenshot check: the pick was lost at the card. */
export function resendOpts(turn: Turn, opts: { refresh?: boolean } = {}): { depth?: "speed" | "balanced" | "deep"; refresh?: boolean } {
  return turn.depthPick ? { ...opts, depth: turn.depthPick } : { ...opts };
}

/** One event changes the newest turn. Pure: the same events always give the same turn. */
export function apply(turn: Turn, e: ChatEvent): Turn {
  switch (e.kind) {
    case "plan": return { ...turn, job: e.job, sure: e.sure, model: e.model, why: e.why, unload: e.unload };
    case "loading": return { ...turn, loading: true, model: e.model };
    case "token": return { ...turn, loading: false, answer: turn.answer + e.text };
    case "ask": return { ...turn, loading: false, ask: { code: e.code, detail: e.detail } };
    case "thinking": return { ...turn, loading: false, thinking: turn.thinking + e.text };
    case "web_ask": return { ...turn, loading: false, webAsk: { reason: e.reason, understood: e.understood, queries: e.queries, clean: e.clean, private: e.private } };
    case "understood": return { ...turn, understood: { text: e.text, route: e.route, deep: e.deep } };
    case "searching": return { ...turn, web: { query: e.query, reason: e.reason, steps: [], depth: e.depth, picked: e.picked, rounds: e.rounds } };
    case "web_saved": return { ...turn, web: { ...turn.web, query: turn.web?.query ?? "", saved: { from_saved: e.from_saved, fetched: e.fetched, oldest: e.oldest, stale: e.stale } } };
    case "web_step": return { ...turn, web: { ...turn.web, query: turn.web?.query ?? "", steps: [...(turn.web?.steps ?? []), [e.step, e.detail]] } };
    case "checked": return { ...turn, web: { ...turn.web, query: turn.web?.query ?? "", checked: e.numbers } };
    case "sources": return { ...turn, web: { ...turn.web, query: e.query, at: e.at, sources: e.sources } };
    case "web_failed": return { ...turn, web: { ...turn.web, query: turn.web?.query ?? "", failed: e.code } };
    case "done": return { ...turn, loading: false, model: e.model, done: { finish: e.finish, first_ms: e.first_ms, total_ms: e.total_ms, load_ms: e.load_ms } };
    case "error": return { ...turn, loading: false, error: { code: e.code, detail: e.detail } };
    // an event this screen doesn't know yet (a newer engine) leaves the turn as it was, never blank
    default: return turn;
  }
}

/** Still working: not finished, not failed, and not waiting for Ali's answer on a web card. */
export const busy = (turn: Turn | undefined) => !!turn && !turn.done && !turn.error && !turn.webAsk;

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
  if (turn.web?.sources) parts.push(t(lang, "web.meta", { n: turn.web.sources.filter((s) => s.opened).length }));
  if (turn.web?.failed) parts.push(t(lang, "web.old"));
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
  stopped: "chat.err.stopped",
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
    web: s.web ? { query: s.web.query, at: s.web.at || undefined, sources: s.web.failed ? undefined : s.web.sources, failed: s.web.failed ?? undefined, steps: s.web.steps ?? [], checked: s.web.checked ?? [], saved: s.web.saved ?? undefined } : undefined,
    understood: s.web?.understood ? { text: s.web.understood, route: "search", deep: false } : undefined,
  };
}

// ---- Web search lines (docs/WEB_SEARCH.md U1–U7) ----
const WHY: Record<string, Key> = {
  asked: "web.why.asked", link: "web.why.link", rate: "web.why.rate", price_now: "web.why.price_now", news: "web.why.news",
  weather: "web.why.weather", results: "web.why.results", latest: "web.why.latest", chosen: "web.why.chosen", model: "web.why.model",
};
/** U1: why this question needs the internet, in plain words. */
export const webWhy = (lang: Lang, reason: string) => t(lang, WHY[reason] ?? "web.why.chosen");

const KIND: Record<string, Key> = { name: "web.kind.name", money: "web.kind.money", phone: "web.kind.phone", email: "web.kind.email", national_id: "web.kind.national_id" };
/** "a client's name and a phone number": each kind once, joined naturally. Unknown kinds still count as private. */
export function kindsList(lang: Lang, kinds: string[]): string {
  const names = [...new Set(kinds.map((k) => t(lang, KIND[k] ?? "web.kind.other")))];
  return names.length <= 1 ? names.join("") : names.slice(0, -1).join(lang === "ar" ? "، " : ", ") + t(lang, "web.and") + names[names.length - 1];
}

/** U5: "This has a client's name and a phone number". */
export const privateLine = (lang: Lang, kinds: string[]) => t(lang, "web.private", { list: kindsList(lang, kinds) });

const FAILED: Record<string, Key> = { offline: "web.failed.offline", blocked: "web.failed.blocked", service: "web.failed.service" };
/** U7: the search couldn't run, so the answer is from the laptop and may be old (shown by code, never left to the model). */
export const webFailedLine = (lang: Lang, code: string) => t(lang, FAILED[code] ?? "web.failed.service");

const STEP: Record<string, Key> = { known: "web.step.known", search: "web.step.search", read: "web.step.read", round: "web.step.round", blocked: "web.step.blocked", cleaned: "web.step.cleaned" };
/** S3: one research step as a line ("Searching: …", "Reading nbe.com.eg"). A cleaned line names kinds, never the private words. */
export function stepLine(lang: Lang, step: string, detail: string): string {
  return stepLines(lang, step, detail).join(" · ");
}

const SITE: Record<string, string> = { duckduckgo: "DuckDuckGo", yahoo: "Yahoo", mojeek: "Mojeek", wikipedia: "Wikipedia", "wikipedia-ar": "ويكيبيديا" };
const ENG: Record<string, Key> = { blocked: "web.eng.blocked", offline: "web.eng.offline", service: "web.eng.service" };
const WORDS: Record<string, Key> = { not_downloaded: "web.step.wordsNot", no_room: "web.step.wordsRoom", failed: "web.step.wordsFailed" };
const num = (x: string) => (/^\d+$/.test(x) ? Number(x) : NaN);

/** One research step as one or more lines. "engines" (R1) gives what each site did, then the merge;
 *  "meaning" (R3) says how the paragraphs were picked. Unknown or broken details fall back safely. */
export function stepLines(lang: Lang, step: string, detail: string): string[] {
  if (step === "cleaned") return [t(lang, "web.step.cleaned", { list: kindsList(lang, detail.split(",").filter(Boolean)) })];
  if (step === "round") {
    const [n, of] = detail.split("/");
    return [of ? t(lang, "web.step.round2", { n: localDigits(lang, n), of: localDigits(lang, of) }) : t(lang, "web.step.round", { n: localDigits(lang, detail) })];
  }
  if (step === "engines") {
    const [sites, ...rest] = detail.split("|");
    const kv = Object.fromEntries(rest.map((p) => p.split(":") as [string, string]));
    const parts = sites.split(",").filter(Boolean).map((p) => {
      const [name, what] = p.split(":");
      const site = SITE[name] ?? name;
      return Number.isFinite(num(what)) ? t(lang, "web.eng.results", { site, n: num(what) }) : t(lang, ENG[what] ?? "web.eng.service", { site });
    });
    const out = [parts.join(" · ")];
    if (Number.isFinite(num(kv.merged ?? "")) && Number.isFinite(num(kv.both ?? ""))) out.push(t(lang, "web.step.merged", { n: num(kv.merged), both: num(kv.both) }));
    return out;
  }
  if (step === "meaning") {
    const [how, a, b] = detail.split(":");
    if (how === "on" && Number.isFinite(num(a))) return [t(lang, "web.step.meaningOn", { n: num(a) })];
    if (how === "words" && Number.isFinite(num(b))) return [t(lang, WORDS[a] ?? "web.step.wordsNot", { n: num(b) })];
    return [t(lang, "web.step.meaningOff")];
  }
  return [t(lang, STEP[step] ?? "web.step.search", { x: detail })];
}

const DEPTH: Record<string, Key> = { speed: "depth.speed", balanced: "depth.balanced", deep: "depth.deep" };
/** The searching card's title: "Searching · Balanced (auto) · round 2 of 3" (round = 1 + rounds started). */
export function searchingTitle(lang: Lang, web: NonNullable<Turn["web"]>): string {
  if (!web.depth || !DEPTH[web.depth]) return t(lang, "web.searching");
  const d = t(lang, DEPTH[web.depth]);
  const depth = t(lang, web.picked ? "web.byYou" : "web.byAuto", { d });
  const of = web.rounds ?? 1;
  if (of <= 1) return t(lang, "web.titleOne", { depth });
  const n = Math.min(of, 1 + (web.steps ?? []).filter(([k]) => k === "round").length);
  return t(lang, "web.title", { depth, n, of });
}

/** R6 under an answer: "saved on this laptop", or "saved 10:42 · 2 h ago" (+ "may be old" when the
 *  internet failed). `nowS`: unix seconds now (passed in, so tests are exact). Empty when not used. */
/** A clock time the way the whole app shows it: 24-hour, the language's own digits, inside a
 *  direction isolate so "10:42" never turns around inside Arabic text. */
export function hhmm(lang: Lang, d: Date): string {
  return "\u2068" + localDigits(lang, `${String(d.getHours()).padStart(2, "0")}:${String(d.getMinutes()).padStart(2, "0")}`) + "\u2069";
}

export function savedLine(lang: Lang, saved: SavedFrom | undefined, nowS: number): string {
  if (!saved || (saved.from_saved === 0 && saved.fetched === 0)) return "";
  if (saved.from_saved === 0) return t(lang, "web.savedNew");
  const time = hhmm(lang, new Date(saved.oldest * 1000));
  const h = Math.max(0, Math.floor((nowS - saved.oldest) / 3600));
  const ago = h === 0 ? t(lang, "web.agoNow") : h < 48 ? t(lang, "web.agoH", { n: h }) : t(lang, "web.agoD", { n: Math.floor(h / 24) });
  return t(lang, saved.stale ? "web.savedStale" : "web.savedAt", { time, ago });
}

/** S4: under the answer, which numbers were found in the sources and which couldn't be confirmed (code decides). */
export function checkedLines(lang: Lang, nums: CheckedNum[] | undefined): { ok: string; unsure: string } {
  const list = nums ?? [];
  const sep = lang === "ar" ? "، " : ", ";
  // "48.50 [1][3]": the number EXACTLY as the answer wrote it (so Ali can find it there), then every
  // source that holds it. Each number sits in direction isolates (U+2068…U+2069): it reads right inside
  // Arabic text, and it is never turned into Arabic digits (found by a test: a lone "48.50" showed as
  // "٤٨٫٥٠" under an answer that says 48.50).
  const iso = (x: string) => `\u2068${x}\u2069`;
  const ok = list.filter((n) => n.sources.length > 0).map((n) => `${iso(n.shown)} ${n.sources.map((k) => `[${localDigits(lang, String(k))}]`).join("")}`);
  const unsure = list.filter((n) => n.sources.length === 0).map((n) => iso(n.shown));
  return { ok: ok.length ? t(lang, "web.check.ok", { list: ok.join(sep) }) : "", unsure: unsure.length ? t(lang, "web.check.unsure", { list: unsure.join(sep) }) : "" };
}

/** "nbe.com.eg" from a link; the link itself if it can't be read. */
export function hostOf(url: string): string {
  try { return new URL(url).hostname.replace(/^www\./, ""); } catch { return url; }
}

/** "10:42" from "2026-12-04 10:42" (local digits in Arabic). */
export function timeOf(lang: Lang, at: string | undefined): string {
  const m = /(\d{1,2}):(\d{2})\s*$/.exec(at ?? "");
  return m ? localDigits(lang, `${m[1].padStart(2, "0")}:${m[2]}`) : "";
}

/** Under each source: where it is, and whether the page was opened (and when). */
export function sourceLine(lang: Lang, s: Source, at: string | undefined): string {
  const when = timeOf(lang, at);
  return [hostOf(s.url), s.opened ? (when ? t(lang, "web.openedAt", { time: when }) : t(lang, "web.opened")) : t(lang, "web.summaryOnly")].join(" · ");
}

/** The chat list's title: the saved title, or "New chat" if it is somehow empty. */
export const rowTitle = (lang: Lang, r: ChatRow) => (r.title.trim() ? r.title : t(lang, "chat.new"));

// ---- Settings → Internet (R6 saved searches, R3 meaning model) ----
/** "4.1 MB" / "٤٫١ ميجا"; under 1 MB → "0.3 MB"; whole MB above 100. */
export function sizeText(lang: Lang, bytes: number): string {
  const mb = Math.max(0, bytes) / 1_000_000;
  const shown = mb >= 100 ? String(Math.round(mb)) : (Math.round(mb * 10) / 10).toFixed(1);
  return localDigits(lang, shown).replace(/(?<=[٠-٩])\.(?=[٠-٩])/, "٫") + (lang === "ar" ? " ميجا" : " MB");
}

/** A model size in the app's own MB (the same number the Models screen shows): "127 MB" / "١٢٧ ميجا". */
export const mbText = (lang: Lang, mb: number) => localDigits(lang, String(Math.max(0, Math.round(mb)))) + (lang === "ar" ? " ميجا" : " MB");

/** The saved-searches line: how many saved pages and their size, or "none yet". */
export const savedSetLine = (lang: Lang, count: number, bytes: number) =>
  count > 0 ? t(lang, "set.saved", { n: count, size: sizeText(lang, bytes) }) : t(lang, "set.savedNone");

/** The meaning model's line: its name, size (MB from its file size) and state. */
export function meaningLine(lang: Lang, m: { name: string; size_mb: number; state: string; have_mb: number }): string {
  const size = mbText(lang, m.size_mb);
  const have = mbText(lang, m.have_mb);
  const state = m.state === "loaded" || m.state === "installed" || m.state === "loading" ? t(lang, "set.meaning.ready")
    : m.state === "downloading" ? t(lang, "set.meaning.downloading", { have, size })
    : m.state === "paused" ? t(lang, "set.meaning.paused", { have, size })
    : m.state === "failed" ? t(lang, "set.meaning.failed") : t(lang, "set.meaning.missing");
  return t(lang, "set.meaning", { name: m.name, size, state });
}
