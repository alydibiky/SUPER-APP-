// The chat's state and every line it shows, in one place, from exact numbers. The screen only draws.
import { shortName } from "./wizardText";
import type { AttachView } from "./attach";
import { fullCard, type DateCard } from "./chat";
import type { ChatEvent, ChatRow, CheckedCite, CheckedNum, MoneyAsk, MoneyCard, MoneyChoice, SavedFrom, SavedTurn, Source } from "./chat";
import { localDigits, plural, t, type Key, type Lang } from "./i18n";
import { jobLabel } from "./modelsText";
import type { Job } from "./models";
import type { SkillStep } from "./skillsText";
import type { CodeAsk, Heard, LooksAsk, ToolCheck, ToolNote, UsingChip } from "./chat";
import type { Citations, LibUse } from "./library";
import { addToolEvent } from "./toolsText";

export interface Turn {
  user: string; // exactly as Ali typed it
  /** DOC-U5 (U6): the files and folders given with this message, shown as chips on it (names only). */
  files?: AttachView[];
  /** R2: Ali's tap on the depth row for this question (kept when he answers the web card or searches again). */
  depthPick?: "speed" | "balanced" | "deep";
  answer: string;
  thinking: string;
  job?: string;
  sure?: boolean;
  model?: string;
  why?: string;
  /** R-U1: seconds the switch took (only when the model was loaded for this question). */
  loadMs?: number;
  /** R-U3: the big brain offered instead ("Answer with the big brain instead"). */
  other?: string;
  /** T2 (Ali's pick 2026-12-06): step 1, the big brain worked it out (its work, its switch time). */
  think?: { model: string; loadMs: number; text: string };
  /** T2: code's number check of Jais's reply: ok | fixed | brain | load. */
  writer?: string;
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
    /** R4: every cited sentence checked by code (B5, C2, C3), and pages copied from another (C1): [copy, original]. */
    cites?: CheckedCite[]; copies?: [number, number][];
    /** R2: how deep (speed | balanced | deep), whether Ali picked it, and the most rounds it may take. */
    depth?: string; picked?: boolean; rounds?: number;
    /** R6: what came from (or went into) the notebook on this laptop. */
    saved?: SavedFrom;
  };
  /** U1 (money): code's result with today's web rate; U5: the question asked back with buttons. */
  money?: MoneyCard;
  moneyAsk?: MoneyAsk;
  /** Hijri dates (U1–U5): the card Rust worked out. */
  date?: DateCard;
  /** K-U2: the skill steps (the model picked, code checked): read | file | scripts_wait. */
  skills?: SkillStep[];
  /** K-U3: a new skill written in this answer, checked by code; "Save to my skills" keeps it. */
  made?: { name: string; description: string; text: string };
  /** X-AI / M-AI: the tools the AI called itself, in order (done = it ran), and code's number check (AI1). */
  tools?: { note: ToolNote; done: boolean }[];
  toolCheck?: ToolCheck;
  /** The answer after a tool ran is being held while code checks its numbers. */
  checking?: boolean;
  /** C-U2: the code box's question, waiting for Ali's tap (cleared when the tool finishes). */
  codeAsk?: CodeAsk;
  /** DS2c: the assistant this answer uses ("Using: …"). */
  using?: UsingChip;
  /** DS2c: two assistants fit; waiting for Ali's pick (cleared when one is in use or the answer starts). */
  asstAsk?: { id: number; options: [string, string][] };
  /** DS3: the three looks waiting for Ali's tap (gone once the deck is made or he stops). */
  looksAsk?: LooksAsk;
  /** L-U3: Ali's corrections this answer used (code-checked), and whether code made it rewrite once. */
  corrections?: { used: [number, string][]; fixed: boolean };
  /** LIB-U1: the library this answer reads; LIB-U2–U6: its 📖 citations as code checked them. */
  library?: LibUse;
  citations?: Citations;
  /** TR-U2: the recordings of this message written out (exact text, made by code); TR-U3: their progress, or
   * "goes on in the Transcriber" (the turn ends; the question comes back by itself). */
  heard?: Heard[];
  hearing?: { name: string; done_s: number; total_s: number };
  hearLater?: { ids: string[]; name: string; seconds: number };
}

export const newTurn = (user: string, depthPick?: Turn["depthPick"], files?: AttachView[]): Turn => ({ user, depthPick, answer: "", thinking: "", unload: [], loading: false, ...(files?.length ? { files } : {}) });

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
    case "route": return e.step === 1
      ? { ...turn, loading: false, think: { model: e.model, loadMs: e.load_ms, text: "" } }
      : { ...turn, loading: false, model: e.model, loadMs: e.load_ms, other: e.other ?? undefined };
    case "work": return { ...turn, loading: false, think: { model: turn.think?.model ?? "", loadMs: turn.think?.loadMs ?? 0, text: e.all ? e.text : (turn.think?.text ?? "") + e.text } };
    case "writer": return { ...turn, writer: e.state };
    case "token": return { ...turn, loading: false, answer: turn.answer + e.text };
    case "ask": return { ...turn, loading: false, ask: { code: e.code, detail: e.detail } };
    case "thinking": return { ...turn, loading: false, thinking: turn.thinking + e.text };
    case "web_ask": return { ...turn, loading: false, webAsk: { reason: e.reason, understood: e.understood, queries: e.queries, clean: e.clean, private: e.private } };
    case "understood": return { ...turn, understood: { text: e.text, route: e.route, deep: e.deep } };
    case "searching": return { ...turn, web: { query: e.query, reason: e.reason, steps: [], depth: e.depth, picked: e.picked, rounds: e.rounds } };
    case "web_saved": return { ...turn, web: { ...turn.web, query: turn.web?.query ?? "", saved: { from_saved: e.from_saved, fetched: e.fetched, oldest: e.oldest, stale: e.stale } } };
    case "web_step": return { ...turn, web: { ...turn.web, query: turn.web?.query ?? "", steps: [...(turn.web?.steps ?? []), [e.step, e.detail]] } };
    case "checked": return { ...turn, web: { ...turn.web, query: turn.web?.query ?? "", checked: e.numbers, cites: e.cites ?? [], copies: e.copies ?? [] } };
    case "sources": return { ...turn, web: { ...turn.web, query: e.query, at: e.at, sources: e.sources } };
    case "web_failed": return { ...turn, web: { ...turn.web, query: turn.web?.query ?? "", failed: e.code } };
    case "skill": return { ...turn, skills: [...(turn.skills ?? []), { step: e.step, name: e.name, detail: e.detail }] };
    case "skill_made": return { ...turn, made: { name: e.name, description: e.description, text: e.text } };
    case "tool": return { ...turn, loading: false, tools: addToolEvent(turn.tools, e.phase, e.note), codeAsk: e.phase === "done" ? undefined : turn.codeAsk, looksAsk: e.phase === "done" ? undefined : turn.looksAsk };
    // the same "✎" line Rust saves in the chat file, so a reopened chat looks exactly like this one
    case "checking": return { ...turn, checking: true };
    case "code_ask": return { ...turn, codeAsk: e.ask };
    case "using": return { ...turn, using: e.chip, asstAsk: undefined };
    case "assistant_ask": return { ...turn, asstAsk: { id: e.id, options: e.options } };
    case "looks_ask": return { ...turn, looksAsk: e.ask };
    case "replace": return { ...turn, answer: e.text };
    case "corrections": return { ...turn, corrections: { used: e.used, fixed: e.fixed } };
    case "tool_check": return { ...turn, toolCheck: e.check, checking: false };
    case "library": return { ...turn, library: e.using };
    case "citations": return { ...turn, citations: e.citations, checking: false };
    case "money": return { ...turn, loading: false, money: e.card };
    case "money_ask": return { ...turn, loading: false, moneyAsk: e.ask };
    case "date": return { ...turn, loading: false, date: fullCard(e.card) };
    case "done": return { ...turn, loading: false, checking: false, model: e.model, done: { finish: e.finish, first_ms: e.first_ms, total_ms: e.total_ms, load_ms: e.load_ms } };
    case "error": return { ...turn, loading: false, hearing: undefined, error: { code: e.code, detail: e.detail } };
    case "hearing": return { ...turn, hearing: { name: e.name, done_s: e.done_s, total_s: e.total_s } };
    case "heard": return { ...turn, hearing: undefined, heard: [...(turn.heard ?? []).filter((h) => h.id !== e.heard.id), e.heard] };
    case "hear_later": return { ...turn, hearing: undefined, hearLater: { ids: e.ids, name: e.name, seconds: e.seconds } };
    // an event this screen doesn't know yet (a newer engine) leaves the turn as it was, never blank
    default: return turn;
  }
}

/** Still working: not finished, not failed, and not waiting for Ali's answer on a web card. */
export const busy = (turn: Turn | undefined) => !!turn && !turn.done && !turn.error && !turn.webAsk && !turn.hearLater;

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
  // Hijri dates (U1–U5): code, with Egypt's date from the web when it searched
  if (turn.why?.startsWith("hijri")) {
    const parts = [t(lang, turn.why === "hijri_web" ? "chat.tool.hijriWeb" : "chat.tool.hijri")];
    if (turn.done?.first_ms != null) parts.push(t(lang, "chat.first", { s: secs(turn.done.first_ms) }));
    return parts.join(" · ");
  }
  // money (U1–U6): code did the maths with a web rate, or asked instead of guessing
  if (turn.why?.startsWith("money")) {
    const parts = [t(lang, turn.why === "money_ask" ? "chat.tool.moneyAsk" : "chat.tool.money")];
    if (turn.done?.first_ms != null) parts.push(t(lang, "chat.first", { s: secs(turn.done.first_ms) }));
    return parts.join(" · ");
  }
  const model = names[turn.model] ?? turn.model;
  const job = turn.job && JOBS.includes(turn.job) ? jobLabel(lang, turn.job as Job) : turn.job ?? "";
  const parts = [t(lang, "chat.meta", { job, model })];
  if (turn.why === "manual") parts.push(t(lang, "chat.yourPick"));
  if (turn.done?.first_ms != null) parts.push(t(lang, "chat.first", { s: secs(turn.done.first_ms) }));
  // the load time is said once, before the answer, by routeLine (R-U1)
  // (T2: the step lines say the switch times)
  if (turn.done && turn.done.load_ms > 0 && !routeLine(lang, turn, names) && !turn.think) parts.push(t(lang, "chat.loaded", { s: secs(turn.done.load_ms) }));
  if (turn.done?.finish === "stopped_by_you") parts.push(t(lang, "chat.stopped"));
  if (turn.done?.finish === "length") parts.push(t(lang, "chat.cut"));
  if (turn.web?.sources) parts.push(t(lang, "web.meta", { n: turn.web.sources.filter((s) => s.opened).length }));
  if (turn.web?.failed) parts.push(t(lang, "web.old"));
  return parts.join(" · ");
}

const ROUTE_JOBS = ["General", "EgyptianArabic", "Coding", "Search", "Photos", "SecondOpinion"];
/** R-U1: "🔀 Arabic question → the Arabic expert (Jais-3) · loaded in 6.1 s". Only when this question
 * made the app switch model (a load happened); "" otherwise, and for answers made by code. */
export function routeLine(lang: Lang, turn: Turn, names: Record<string, string>): string {
  // one source for the number, so a live chat and the same chat reopened always say the same
  const ms = turn.loadMs ?? turn.done?.load_ms ?? 0;
  // T2: a two-step answer has its own two lines (twoStepLines)
  if (turn.think) return "";
  if (!turn.model || !(ms > 0) || turn.why?.match(/^(tool_|hijri|money)/)) return "";
  const name = names[turn.model] ?? turn.model;
  const job = turn.job && ROUTE_JOBS.includes(turn.job) ? turn.job : "General";
  const who = turn.why === "manual" ? t(lang, "route.yourPick") : t(lang, ("route.q." + job) as Key);
  // the expert's title only when the job's own first choice answered ("best"); a stand-in (fallback) or
  // Ali's pick is named as it is, never "the coder (big brain)"
  const role = turn.why === "best" ? t(lang, ("route.who." + job) as Key, { model: name }) : name;
  // a switch always took some time: never "loaded in 0.0 s"
  return t(lang, "route.line", { who, role, s: secs(Math.max(ms, 100)) });
}

/** T2: the two step lines, "🔀 Step 1: Qwen3.8 (big brain) works it out · switched in 9.4 s" and
 * "🔀 Step 2: Jais-3 writes it in Egyptian Arabic · …". Always shown for a two-step answer (Ali sees
 * who did what); the switch time only when a load happened. Step 2 waits until Jais has come in. */
export function twoStepLines(lang: Lang, turn: Turn, names: Record<string, string>): [string, string] | null {
  if (!turn.think) return null;
  const short = (id: string) => shortName(names[id] ?? id);
  const sw = (ms: number) => (ms > 0 ? t(lang, "route.switched", { s: secs(Math.max(ms, 100)) }) : "");
  const one = t(lang, "route.step1", { model: short(turn.think.model) }) + sw(turn.think.loadMs);
  const two = turn.model && turn.model !== turn.think.model && turn.writer !== "load" ? t(lang, "route.step2", { model: short(turn.model) }) + sw(turn.loadMs ?? 0) : "";
  return [one, two];
}

/** T2: code's check of Jais's reply, in one line ("" when all was fine). */
export function writerLine(lang: Lang, turn: Turn): string {
  return turn.writer && turn.writer !== "ok" ? t(lang, ("chat.writer." + turn.writer) as Key) : "";
}

/** The big brain's work as Ali reads it: without the RESULT marker anywhere in a line (the code reads it;
 * found by the generator: a marker in the middle of a line was shown). Same rule as Rust's `shown_work`. */
export const workText = (text: string) => text.split("\n").map((l) => l.replace(/\s*RESULT:\s*/g, (_m, at: number) => (at === 0 ? "" : " "))).join("\n").trim();

/** R-U3: the "Answer with the big brain instead" button, only after a whole answer from another model. */
export const offerBrain = (turn: Turn): string | null =>
  turn.other && turn.other !== turn.model && turn.done && turn.done.finish !== "stopped_by_you" && !turn.error ? turn.other : null;

export function loadingLine(lang: Lang, turn: Turn, names: Record<string, string>): string {
  const model = names[turn.model ?? ""] ?? turn.model ?? "";
  if (turn.unload.length) return t(lang, "chat.swapping", { model, list: turn.unload.map((u) => names[u] ?? u).join(lang === "ar" ? "، " : ", ") });
  return t(lang, "chat.loading", { model });
}

const ERR: Record<string, Key> = {
  engine_not_ready: "chat.err.engine_not_ready", busy: "chat.err.busy", empty: "chat.err.empty", nothing_downloaded: "chat.err.nothing_downloaded",
  nothing_fits: "chat.err.nothing_fits", manual_too_big: "chat.err.manual_too_big", load: "chat.err.load", engine: "chat.err.engine", in_stream: "chat.err.engine",
  stopped: "chat.err.stopped", busy_test: "chat.err.busy_test", speech_model: "chat.err.speech_model", heard_failed: "chat.err.heard_failed",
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
    ...(s.files?.length ? { files: s.files } : {}),
    user: s.user, answer: s.answer, thinking: s.thinking, job: s.job || undefined, sure: true, model: s.model || undefined, why: s.why || undefined,
    unload: [], loading: false, loadMs: s.load_ms, other: s.other ?? undefined,
    ...(s.think ? { think: { model: s.think.model, loadMs: s.think.load_ms, text: s.think.text } } : {}), ...(s.writer ? { writer: s.writer } : {}),
    done: { finish: s.finish || "stop", first_ms: s.first_ms, total_ms: s.total_ms, load_ms: s.load_ms },
    ask: s.ask ? { code: s.ask[0], detail: s.ask[1] } : undefined,
    web: s.web ? { query: s.web.query, at: s.web.at || undefined, sources: s.web.failed ? undefined : s.web.sources, failed: s.web.failed ?? undefined, steps: s.web.steps ?? [], checked: s.web.checked ?? [], cites: s.web.cites ?? [], copies: s.web.copies ?? [], depth: s.web.depth || undefined, saved: s.web.saved ?? undefined } : undefined,
    understood: s.web?.understood ? { text: s.web.understood, route: "search", deep: false } : undefined,
    money: s.money ?? undefined, moneyAsk: s.money_ask ?? undefined,
    date: s.date ? fullCard(s.date) : undefined,
    skills: s.skills?.length ? s.skills.map((k) => ({ step: k.step, name: k.name, detail: k.detail ?? "" })) : undefined,
    made: s.skill_made ? { name: s.skill_made[0], description: s.skill_made[1], text: s.skill_made[2] } : undefined,
    tools: s.tools?.length ? s.tools.map((note) => ({ note, done: true })) : undefined,
    toolCheck: s.tool_check ?? undefined,
    using: s.using ?? undefined,
    library: s.library ?? undefined,
    citations: s.citations ?? undefined,
    ...(s.heard?.length ? { heard: s.heard } : {}),
    corrections: s.corrections?.length || s.corrections_fixed ? { used: s.corrections ?? [], fixed: !!s.corrections_fixed } : undefined,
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
  // U3 (R4 B2): "✓✓" when 2+ different sites hold it (copies and the same site count once), "✓" for one.
  // Old saved chats have no count: no mark rather than a wrong one.
  const mark = (n: CheckedNum) => (n.sites == null || n.sites <= 0 ? "" : n.sites >= 2 ? " ✓✓" : " ✓");
  const ok = list.filter((n) => n.sources.length > 0).map((n) => `${iso(n.shown)} ${n.sources.map((k) => `[${localDigits(lang, String(k))}]`).join("")}${mark(n)}`);
  const unsure = list.filter((n) => n.sources.length === 0).map((n) => iso(n.shown));
  return { ok: ok.length ? t(lang, "web.check.ok", { list: ok.join(sep) }) : "", unsure: unsure.length ? t(lang, "web.check.unsure", { list: unsure.join(sep) }) : "" };
}

/** U3: the key under the marks, only when a mark is shown. */
export const marksKey = (lang: Lang, nums: CheckedNum[] | undefined) => ((nums ?? []).some((n) => (n.sites ?? 0) > 0 && n.sources.length > 0) ? t(lang, "web.marks") : "");

/** "nbe.com.eg" from a link; the link itself if it can't be read. */
export function hostOf(url: string): string {
  try { return new URL(url).hostname.replace(/^www\./, ""); } catch { return url; }
}

/** "10:42" from "2026-12-04 10:42" (local digits in Arabic). */
export function timeOf(lang: Lang, at: string | undefined): string {
  const m = /(\d{1,2}):(\d{2})\s*$/.exec(at ?? "");
  return m ? localDigits(lang, `${m[1].padStart(2, "0")}:${m[2]}`) : "";
}

const MONTHS: Record<Lang, string[]> = {
  en: ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"],
  ar: ["يناير", "فبراير", "مارس", "أبريل", "مايو", "يونيو", "يوليو", "أغسطس", "سبتمبر", "أكتوبر", "نوفمبر", "ديسمبر"],
};
/** "2024-03-05" → "5 Mar 2024" / "٥ مارس ٢٠٢٤" (in an isolate). Anything else → "" (never a guessed date). */
export function dayText(lang: Lang, iso: string | undefined): string {
  const m = /^(\d{4})-(\d{2})-(\d{2})$/.exec(iso ?? "");
  if (!m) return "";
  const [y, mo, d] = [Number(m[1]), Number(m[2]), Number(m[3])];
  if (mo < 1 || mo > 12 || d < 1 || d > 31) return "";
  return "\u2068" + localDigits(lang, `${d} ${MONTHS[lang][mo - 1]} ${y}`) + "\u2069";
}

const SKIND: Record<string, Key> = { official: "web.skind.official", maker: "web.skind.maker", market: "web.skind.market", news: "web.skind.news", reference: "web.skind.reference", forum: "web.skind.forum", unknown: "web.skind.unknown" };
const LEVEL: Record<string, Key> = { high: "web.level.high", medium: "web.level.medium", low: "web.level.low" };

/** Under each source: where it is, whether the page was opened (and when), and (R4, by code) its kind
 *  and its own date — "date unknown" when an opened page gives none (U4). Old chats show what they have. */
export function sourceLine(lang: Lang, s: Source, at: string | undefined): string {
  const when = timeOf(lang, at);
  const parts = [hostOf(s.url), s.opened ? (when ? t(lang, "web.openedAt", { time: when }) : t(lang, "web.opened")) : t(lang, "web.summaryOnly")];
  if (s.kind) parts.push(t(lang, SKIND[s.kind] ?? "web.skind.unknown"));
  const day = dayText(lang, s.date);
  if (day) parts.push(t(lang, "web.dated", { day }));
  else if (s.kind && s.opened) parts.push(t(lang, "web.dateUnknown"));
  if (s.old) parts.push(t(lang, "web.oldTag"));
  return parts.join(" · ");
}

/** U5: the reliability tag ("Reliability: high"), or "" for old chats. */
export const levelTag = (lang: Lang, s: Source) => (s.level && LEVEL[s.level] ? t(lang, LEVEL[s.level]) : "");

/** U5 "Why?": each reason code from the engine as a plain line, then the result. Unknown codes are skipped. */
export function whyLines(lang: Lang, s: Source): string[] {
  const out: string[] = [];
  for (const w of s.why ?? []) {
    const [k, v] = [w.slice(0, w.indexOf(":") < 0 ? w.length : w.indexOf(":")), w.includes(":") ? w.slice(w.indexOf(":") + 1) : ""];
    if (k === "kind") out.push(t(lang, "web.why2.kind", { kind: t(lang, SKIND[v] ?? "web.skind.unknown") }));
    else if (k === "date" && v === "unknown") out.push(t(lang, "web.why2.noDate"));
    else if (k === "date" && dayText(lang, v)) out.push(t(lang, "web.why2.date", { day: dayText(lang, v) }));
    else if (k === "old") out.push(t(lang, "web.why2.old"));
    else if (k === "agree" && /^\d+$/.test(v)) out.push(t(lang, "web.why2.agree", { n: Number(v) }));
  }
  if (levelTag(lang, s)) out.push(t(lang, "web.why2.result", { level: levelTag(lang, s) }));
  return out;
}

/** U9: "[3] is a copy of [2], so it counts once". Pairs that point at no listed source are skipped. */
export function copyLines(lang: Lang, copies: [number, number][] | undefined, nSources: number): string[] {
  const n = (k: number) => `[${localDigits(lang, String(k))}]`;
  return (copies ?? []).filter(([c, o]) => c >= 1 && o >= 1 && c <= nSources && o <= nSources && c !== o).map(([c, o]) => t(lang, "web.copyOf", { copy: n(c), of: n(o) }));
}

/** The copy a source is (for its line in the list): "copy of [2]", or "". */
export function copyTag(lang: Lang, copies: [number, number][] | undefined, k: number): string {
  const hit = (copies ?? []).find(([c]) => c === k);
  return hit ? t(lang, "web.copyTag", { of: `[${localDigits(lang, String(hit[1]))}]` }) : "";
}

const QUAL: Record<string, Key> = { up_to: "web.qual.up_to", about: "web.qual.about", from: "web.qual.from" };
/** A sentence as quoted in a warning: whole if short, else cut at a word with "…". Ali's answer text, untouched otherwise. */
export function quote(s: string, max = 140): string {
  const one = s.replace(/\s+/g, " ").trim();
  if ([...one].length <= max) return one;
  const cut = [...one].slice(0, max).join("");
  const sp = cut.lastIndexOf(" ");
  return (sp > max * 0.6 ? cut.slice(0, sp) : cut) + "…";
}

/** U7 / U10 / U11: one warning per cited sentence that code could not back up. "ok" and "unchecked"
 *  give none. Numbers and model names sit in isolates, so they read right inside Arabic. */
export function citeWarnings(lang: Lang, cites: CheckedCite[] | undefined): string[] {
  const iso = (x: string) => `\u2068${x}\u2069`;
  const src = (c: CheckedCite) => c.cited.map((k) => `[${localDigits(lang, String(k))}]`).join("");
  const out: string[] = [];
  for (const c of cites ?? []) {
    const s = iso(quote(c.sentence));
    const [a, b] = (c.detail ?? "").split("|");
    if (c.state === "number_missing") out.push(t(lang, "web.cite.number", { s, n: iso(a || "?"), src: src(c) }));
    else if (c.state === "words_missing") out.push(t(lang, "web.cite.words", { s, src: src(c) }));
    else if (c.state === "unknown_source") out.push(t(lang, "web.cite.unknown", { s, src: src(c) }));
    else if (c.state === "other_thing" && a && b) out.push(t(lang, "web.cite.other", { s, n: iso(a), model: iso(b), src: src(c) }));
    else if (c.state === "qualifier_dropped" && a && QUAL[b]) out.push(t(lang, "web.cite.qual", { s, src: src(c), said: t(lang, QUAL[b], { n: iso(a) }) }));
  }
  return out;
}

/** U1: a Deep search that found sources ends as a report card. */
export const isReport = (turn: Turn) => turn.web?.depth === "deep" && !!turn.web.sources?.length && !turn.web.failed;

/** "2 min 40 s" / "٢ د ٤٠ ث"; under a minute "40 s". */
export function minSec(lang: Lang, ms: number): string {
  const s = Math.max(0, Math.round((Number.isFinite(ms) ? ms : 0) / 1000));
  const [m, r] = [Math.floor(s / 60), s % 60];
  return m > 0 ? t(lang, "web.minSec", { m, s: r }) : t(lang, "web.sec", { s: r });
}

/** U1 header: "19 pages read · 7 used · 3 rounds · 2 min 40 s". Used = different sources the answer
 *  cites that are in the list (code counts the [n]); rounds = rounds started (at least 1). */
export function reportStats(lang: Lang, turn: Turn): string {
  const list = turn.web?.sources ?? [];
  const read = list.filter((s) => s.opened).length;
  const used = new Set([...(turn.answer.matchAll(/\[(\d{1,3})\]/g))].map((m) => Number(m[1])).filter((k) => k >= 1 && k <= list.length)).size;
  const rounds = Math.max(1, (turn.web?.steps ?? []).filter(([k]) => k === "round").length + 1);
  const parts = [plural(lang, "pages", read), plural(lang, "used", used), plural(lang, "rounds", rounds)];
  if (turn.done) parts.push(minSec(lang, turn.done.total_ms));
  return parts.join(" · ");
}

/** U2: the lines Start sends: the ticked ones, tidied, empty and repeated ones dropped, at most 6
 *  (the same limit as the app's back end, MAX_LINES). Ali's words otherwise untouched. */
export const PLAN_MAX = 6;
export function planLines(rows: { text: string; on: boolean }[]): string[] {
  const out: string[] = [];
  for (const r of rows) {
    const q = r.text.replace(/\s+/g, " ").trim();
    if (r.on && q && !out.includes(q)) out.push(q);
  }
  return out.slice(0, PLAN_MAX);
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

// ---------- Money (U1–U6, Ali's OK 2026-12-05): every line of the card, from Rust's exact numbers ----------

const CURS = ["USD", "EUR", "EGP", "SAR", "AED", "GBP", "KWD", "QAR", "OMR", "BHD", "JOD", "CNY", "TRY", "JPY", "CHF", "CAD", "AUD", "INR", "RUB"];

/** A number from Rust ("78,967.93"), in Arabic with Arabic digits and marks (٧٨٬٩٦٧٫٩٣). The value never changes. */
export function moneyNum(lang: Lang, s: string): string {
  if (lang !== "ar") return s;
  return localDigits(lang, s).replace(/(?<=[٠-٩]),(?=[٠-٩])/g, "٬");
}

/** A currency's name ("Kuwaiti dinar" / "دينار كويتي"); an unknown code stays as written. */
export function curName(lang: Lang, code: string): string {
  return CURS.includes(code) ? t(lang, ("cur." + code) as Key) : code;
}

/** Short in a result line: the code in English (as banks write it), the name in Arabic. */
export const curShort = (lang: Lang, code: string) => (lang === "ar" ? curName(lang, code) : code);

/** A plain amount from a button ("1500", "1.5") with thousands marks for reading: "1,500", "1.5". */
export function plainShown(amount: string): string {
  const [i, f] = amount.split(".");
  const g = i.replace(/\B(?=(\d{3})+(?!\d))/g, ",");
  return f !== undefined ? `${g}.${f}` : g;
}

/** The big line: "1,500.00 EUR = 78,967.93 EGP". */
export const moneyResult = (lang: Lang, c: MoneyCard) => `${moneyNum(lang, c.amount)} ${curShort(lang, c.from)} = ${moneyNum(lang, c.value)} ${curShort(lang, c.to)}`;

/** "Rate: 1 EUR = 52.6453 EGP". */
export const moneyRate = (lang: Lang, c: MoneyCard) => t(lang, "money.rate", { from: curShort(lang, c.from), rate: moneyNum(lang, c.rate), to: curShort(lang, c.to) });

/** The rate site's own update time ("Fri, 05 Dec 2026 00:02:31 +0000") as a day: "2026-12-05"; unreadable → as written. */
export function updatedDay(updated: string): string {
  const d = new Date(updated);
  if (!updated || Number.isNaN(d.getTime())) return updated;
  return d.toISOString().slice(0, 10);
}

const isoM = (x: string) => `\u2068${x}\u2069`;

/** "open.er-api.com · updated 5 Dec 2026" (site names kept left-to-right inside Arabic). */
export const moneySource = (lang: Lang, c: MoneyCard) => t(lang, "money.source", { site: isoM(c.source), day: dayText(lang, updatedDay(c.updated)) || isoM(c.updated) });

/** ✓✓ when a second site shows the same rate (code checked it), else ✓ one site. */
/** U1: "🏦 At the bank (nbe.com.eg): buy 52.55 / sell 52.75 → 78,825.00 to 79,125.00 EGP". Empty when there is none. */
export const moneyBank = (lang: Lang, c: MoneyCard) => c.bank
  ? t(lang, "money.bank", { site: isoM(c.bank.site), buy: moneyNum(lang, c.bank.buy), sell: moneyNum(lang, c.bank.sell), low: moneyNum(lang, c.bank.low), high: moneyNum(lang, c.bank.high), to: curShort(lang, c.to) })
  : "";
export const moneyCheck = (lang: Lang, c: MoneyCard) => (c.second ? t(lang, "money.two", { site: isoM(c.second) }) : t(lang, "money.one"));

/** The computation exactly as code did it, with the site's own rates: "1,500.00 × 52.645284 = 78,967.93". */
export function moneyMaths(lang: Lang, c: MoneyCard): string {
  const calc = [moneyNum(lang, c.amount), ...c.hops.map((h) => `${h.back ? "÷" : "×"} ${moneyNum(lang, h.rate)}`), "=", moneyNum(lang, c.value)].join(" ");
  return t(lang, "money.maths", { calc });
}

/** U4: the steps when the direct rate wasn't there (the opposite rate, or through the US dollar). Empty for direct. */
export function moneySteps(lang: Lang, c: MoneyCard): string[] {
  if (c.route === "direct" || !c.hops.length) return [];
  const head = t(lang, c.route === "opposite" ? "money.route.opposite" : "money.route.via_usd");
  return [head, ...c.hops.map((h, k) => t(lang, "money.step", { k: k + 1, from: curShort(lang, h.from), rate: moneyNum(lang, h.rate), to: curShort(lang, h.to) }))];
}

/** "I read “1.500” as 1,500.00 EUR." (Ali's own words kept exactly), or who read it. */
export function moneyRead(lang: Lang, c: MoneyCard): string {
  if (c.by === "ali") return t(lang, "money.yourPick");
  // Ali's own words go in untouched (found by the test: "1.500" became "١٫٥٠٠" because t() localises plain numbers)
  const line = c.amount_text ? t(lang, "money.read", { text: isoM(c.amount_text), amount: moneyNum(lang, c.amount), cur: curName(lang, c.from) }) : "";
  return c.by === "code" ? [line, t(lang, "money.byCode")].filter(Boolean).join(" ") : line;
}

/** A button: "1.5 euro → Egyptian pound" (the arrow follows the reading direction: ← in Arabic). */
export const choiceLabel = (lang: Lang, ch: MoneyChoice) => `${moneyNum(lang, plainShown(ch.fix.amount))} ${curName(lang, ch.fix.from)} ${lang === "ar" ? "←" : "→"} ${curName(lang, ch.fix.to)}`;

/** The question when the app asks (U5). */
export function moneyAskTitle(lang: Lang, a: MoneyAsk): string {
  const key = (["amount", "currency", "target"].includes(a.why) ? "money.ask." + a.why : "money.ask.unsure") as Key;
  return t(lang, key, { word: a.why === "target" ? curName(lang, a.word) : a.word });
}

/** A money turn shows its card instead of the plain answer line (the line stays in the chat's memory). */
export const moneyHidesAnswer = (turn: Turn) => !!(turn.money || turn.moneyAsk || turn.date);
