// Talks to the Rust chat desk (src-tauri/src/chat.rs). The answer arrives word by word as "chat" events.
// Outside the app (browser previews, screenshots) a clearly labelled preview plays an example instead.
import * as asst from "./assistants";
import { PREVIEW_MATHS } from "./mathsPreview";
import type { Line } from "./transcriber";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { PREVIEW_PAGE_1 } from "./previewPages";
import { inTauri } from "./engine";
import { previewCorrections } from "./corrections";
import { previewTake, type AttachView, type OwnDetail } from "./attach";
import type { Citations, LibUse } from "./library";
import { previewTakeSkip } from "./skills";

export type ChatEvent =
  | { kind: "plan"; job: string; sure: boolean; model: string; why: string; unload: string[] }
  | { kind: "loading"; model: string }
  /** R-U1/R-U3: the model answering, its load time (0 = no switch) and the big brain to offer instead. */
  | { kind: "route"; model: string; job: string; load_ms: number; other: string | null; step?: number }
  /** T2 (Ali's pick 2026-12-06): the big brain's work in step 1 (all = replaces what was there). */
  | { kind: "work"; text: string; all: boolean }
  /** T2: code's number check of Jais's reply: ok | fixed | brain | load. */
  | { kind: "writer"; state: string }
  | { kind: "token"; text: string }
  | { kind: "ask"; code: string; detail: string }
  | { kind: "thinking"; text: string }
  | { kind: "web_ask"; reason: string; understood: string; queries: string[]; clean: string[]; private: string[] }
  | { kind: "understood"; text: string; route: string; deep: boolean; depth?: string }
  | { kind: "web_step"; step: string; detail: string }
  /** R4: the numbers (S4/B2), every cited sentence (B5, C2, C3) and pages copied from another (C1). */
  | { kind: "checked"; numbers: CheckedNum[]; cites?: CheckedCite[]; copies?: [number, number][] }
  | { kind: "searching"; query: string; reason: string; depth?: string; picked?: boolean; rounds?: number }
  /** R6: the notebook on this laptop was used: read from it (from_saved) and/or saved into it (fetched). */
  | { kind: "web_saved"; from_saved: number; fetched: number; oldest: number; stale: boolean }
  | { kind: "sources"; query: string; at: string; sources: Source[] }
  | { kind: "web_failed"; code: string }
  /** U1 (money, Ali's OK 2026-12-05): code's result with the web rate. */
  | { kind: "money"; card: MoneyCard }
  /** U5: the question can be read more than one way: buttons. */
  | { kind: "money_ask"; ask: MoneyAsk }
  /** Hijri dates (Ali's OK 2026-12-05, U1–U5): worked out in Rust (src-tauri/src/date_turn.rs). */
  | { kind: "date"; card: DateCard }
  /** K-U2: a skill step (read | file | scripts_wait), decided by the model and checked by code in Rust. */
  | { kind: "skill"; step: string; name: string; detail: string }
  /** K-U3: the answer holds a new skill (checked by code); Ali's tap saves it. */
  | { kind: "skill_made"; name: string; description: string; text: string }
  /** X-AI / M-AI (AI1): the AI called a tool itself (phase "call", then "done" with what it gave back). */
  | { kind: "tool"; phase: "call" | "done"; note: ToolNote }
  /** AI1: code looked for every number of the answer in the tools' results; on a mismatch the model fixed it. */
  | { kind: "tool_check"; check: ToolCheck }
  /** Ali's "Yes" (2026-12-05): the answer after a tool ran is held while code checks its numbers. */
  | { kind: "checking" }
  /** C-U2: the turn waits for Ali's Allow once / No. */
  | { kind: "code_ask"; ask: CodeAsk }
  /** DS2c: the assistant this answer uses ("Using: …" with Change); how: auto | chosen | asked */
  | { kind: "using"; chip: UsingChip }
  /** DS2c: two assistants fit equally; Ali picks one (or neither) before the answer starts */
  | { kind: "assistant_ask"; id: number; options: [string, string][] }
  /** DS3/DS3b: the deck's first slide in three looks; Ali taps Use this / Mix / 3 more. */
  | { kind: "looks_ask"; ask: LooksAsk }
  /** The AI's rewrite after a wrong number: replaces the whole answer (the wrong one was never shown). */
  | { kind: "replace"; text: string }
  /** L-U3: Ali's corrections this answer used (code-checked): [id, question]; fixed: rewritten once by code's check. */
  | { kind: "corrections"; used: [number, string][]; fixed: boolean }
  /** LIB-U1: the library this answer reads ("📚 Using Crane manuals · Change"). */
  | { kind: "library"; using: LibUse }
  /** LIB-U2–U6: every 📖 of the answer, checked by code (after up to 3 rewrites). */
  | { kind: "citations"; citations: Citations }
  | { kind: "done"; model: string; finish: string; first_ms: number | null; total_ms: number; load_ms: number }
  /** TR-U2/U3: the recordings in this message being written out; one written out (its exact text); a long one goes on in
   * the 🎙 Transcriber and this question is asked again by itself when it is done. */
  | { kind: "hearing"; name: string; done_s: number; total_s: number }
  | { kind: "heard"; heard: Heard }
  | { kind: "hear_later"; ids: string[]; name: string; seconds: number; text: string }
  | { kind: "error"; code: string; detail: string };

/** What one tool did (src-tauri/src/tool_box.rs). output — maths: the answers; remember: saved | already |
 *  refused:<why>; recall: how many facts were found. */
export interface UsingChip { id: string; name: string; theme: string; how: string }
export interface ToolNote { tool: string; ok: boolean; input: string; output: string; kind?: string; checked?: boolean; memory_id?: number; forgot?: number[]; group?: string; code?: CodeDetail; maths?: MathsDetail; file?: FileDetail; /** DOC-U5 (U8): the new copies made from Ali's own files. */ own?: OwnDetail | null; /** X2: where each value came from in Ali's Excel folder. */ excel?: ExcelDetail | null }
export interface ExcelDetail { folder: string; op: string; sources: { file: string; sheet: string; cell: string }[] }
/** X-U1–U4 (src-tauri/src/tool_box.rs MathsDetail): what was understood, the checked steps, the request. */
export interface MathsReq { op: string; expr?: string; exprs?: string[]; var?: string; from?: string; to?: string; at?: string; order?: number; matrix?: string[][] }
export interface MathsStep { say: string; math: string; ok: boolean }
export interface MathsDetail { req: MathsReq; understood: string[]; answer: string[]; steps: MathsStep[]; real_count?: number; complex_count?: number; long_exact?: boolean }
export interface MathsRun { ok: boolean; kind?: string; checked: boolean; refused?: string | null; detail: MathsDetail }

/** X-U3: the maths panel solves with the helper directly (no AI), with the same check and steps. */
export async function mathsRun(req: MathsReq): Promise<MathsRun> {
  if (inTauri()) return invoke<MathsRun>("maths_run", { req });
  const hit = previewMaths(req);
  if (hit) return hit;
  return { ok: false, checked: false, refused: "preview", detail: { req, understood: [], answer: [], steps: [] } };
}
/** Preview: the helper's real results for Ali's examples (mathsPreview.ts). */
function previewMaths(req: MathsReq): MathsRun | null {
  const key = (q: Record<string, unknown>) => String(q.op) + "|" + String(q.expr ?? "").replace(/\s+/g, "").replace(/\*/g, "");
  const hit = PREVIEW_MATHS.find((p) => key(p.req) === key(req as unknown as Record<string, unknown>));
  if (!hit) return null;
  const r = hit.result as { ok: boolean; kind?: string; checked?: boolean; understood: string[]; answer: string[]; steps: MathsStep[]; real_count?: number; complex_count?: number; long_exact?: boolean };
  return { ok: r.ok, kind: r.kind, checked: !!r.checked, detail: { req, understood: r.understood, answer: r.answer, steps: r.steps, real_count: r.real_count, complex_count: r.complex_count, long_exact: r.long_exact } };
}
/** C-U3: what "Show code + output" holds (src-tauri/src/code_tool.rs). */
export interface CodeDetail { code: string; stdout: string; stderr: string; exit: number | null; timed_out: boolean; ms: number; tries: number; internet: boolean; saved: string[]; not_saved: string[] }
/** C-U2: the code wants the internet or to save files: Allow once / No. files: [name, bytes]. */
export interface CodeAsk { id: number; why: "internet" | "save" | "money" | "price" | "forget" | "assistant" | "use_files" | "skill" | "mcp" | "site"; purpose: string; code: string; files: [string, number][]; money?: [string, string, string][]; /** M-U2/M-U4: [group, text, id] */ facts?: [string, string, string][] }
/** F-U1–U4 (src-tauri/src/file_tool.rs FileDetail): the file card. failed: [where, formula, why]; money: [label, value, cell]. */
export interface FileDetail {
  kind: string; name: string; path: string; size: number; formulas: number; formulas_ok: number; failed: [string, string, string][]; money: [string, string, string][]; rtl: boolean; template: string; tries: number;
  /** DOC-U2/U3: pages, small pictures of the first pages, what code checked, problems left, problems fixed on earlier tries ([page, what, detail]). */
  pages?: number; pictures?: string[]; checked?: string[]; problems?: [string, string, string][]; fixed?: [string, string, string][];
  /** DS1 + DS5: a designed deck: its brief and the design check (src-tauri/src/file_tool.rs DesignView). */
  design?: DesignView | null;
  /** DS-W: the look a Word or PDF page got ("" = a company template). */
  paper?: string;
  /** DOC-U4: why a Word file has no page pictures ("office_missing" → the card offers LibreOffice). */
  office?: string;
}
/** DS1 + DS5: checks are [name, points, of]; problems [slide ("0" = whole deck), what, detail]. */
export interface DesignView {
  score: number; pass: boolean; checks: [string, number, number][]; problems: [string, string, string][];
  theme: string; mood: string; colors: string[]; fonts: string[]; motif: string; layouts: string[]; changed: string[];
}

/** F-U1: Open the file, or show it in its folder (only files the app saved in Documents › Super App). */
export async function fileOpen(path: string, folder: boolean): Promise<void> {
  if (inTauri()) await invoke("file_open", { path, folder });
}

/** Ali's tap on the code box's question. */
export async function codeAnswer(id: number, allow: boolean): Promise<void> {
  if (inTauri()) await invoke("code_answer", { id, allow });
  else previewCodeAnswer?.(allow);
}
let previewCodeAnswer: ((allow: boolean) => void) | null = null;

/** DS3: one look = a picture of the real first slide made in it (src-tauri/src/file_tool.rs LookView). */
export interface LookView { look: string; label: string; colors: string[]; fonts: string[]; picture: string }
export interface LooksAsk { id: number; looks: LookView[]; more: boolean; round: number }
/** Ali's tap on the three looks: "use:<look>", "mix:<colours of>+<style of>", "more"; null = stop. */
export async function looksAnswer(id: number, answer: string | null): Promise<void> {
  if (inTauri()) await invoke("looks_answer", { id, answer });
  else previewLooksAnswer?.(answer);
}
let previewLooksAnswer: ((answer: string | null) => void) | null = null;
/** verdict: ok | fixed (rewritten before showing) | still_unknown (rewrite still has unknown numbers) | model_says_ok | unchecked. */
export interface ToolCheck { numbers: number; unknown: string[]; verdict: string; fix?: string }

/** "Undo" under "🧠 Remembered": the fact goes to memory's trash (nothing is erased). */
export async function memoryUndo(id: number): Promise<void> {
  if (inTauri()) await invoke("memory_undo", { id });
}

/** One web page behind an answer. `opened`: the page itself was read, not only its short summary. */
export interface Source {
  title: string; url: string; opened: boolean;
  /** R4 (worked out by code): kind of site, the page's own date ("2024-03-05"), reliability, old for
   *  this question, and the reasons behind "Why?" ("kind:maker", "date:unknown", "old"). Old chats lack them. */
  kind?: string; date?: string; level?: string; old?: boolean; why?: string[];
}

/** R4 B5: one answer sentence that cites sources, checked by code. state: ok | unknown_source |
 *  number_missing | words_missing | unchecked | other_thing | qualifier_dropped.
 *  detail: number_missing "52"; other_thing "52|LTM1100-5.2"; qualifier_dropped "100|up_to". */
export interface CheckedCite { sentence: string; cited: number[]; state: string; detail?: string }

/** R6: how much of a web answer came from the copies saved on this laptop. `oldest`: unix seconds. */
export interface SavedFrom { from_saved: number; fetched: number; oldest: number; stale: boolean }

/** A number from the answer and the sources ([1] = 1) whose text holds it. Empty = couldn't confirm. */
export interface CheckedNum { shown: string; sources: number[]; /** R4 B2: different sites (0 in old chats). */ sites?: number }

/** One month's "Egypt announced" change: offset −1 / 0 / +1, null = cleared. */
export interface FixChange { year: number; month: number; offset: number | null }
export interface HolidayRow { date: string; code: string; kind: "fixed" | "moon" | "easter" | "announced" | string }
/** The date card. kind: today | to_greg | to_hijri | when | holidays | working. Dates are ISO ("2027-03-09"). */
export interface DateCard {
  kind: string; greg?: string | null; last?: string | null; hijri?: [number, number, number] | null; calc: string;
  announced: boolean; expected: boolean; in_table: boolean; days_from_today?: number | null; event?: string; year?: number | null;
  holidays: HolidayRow[]; count?: number | null; without?: number | null; from?: string | null; to?: string | null;
  /** today only: "web" | "laptop"; why on the laptop: offline | not_sure | no_web */
  source?: string; why?: string; sites: string[]; laptop?: [number, number, number] | null;
  /** what "Use Egypt's date" changes (the month first, then the neighbours it forces) */
  fix: FixChange[];
}
/** The search line for today's Hijri date (the same fixed words as in Rust: nothing about Ali). */
export const HIJRI_QUERY = "التاريخ الهجري اليوم في مصر";
/** Rust sends optional lists only when they hold something: fill them so the screen can count on them. */
export const fullCard = (c: Partial<DateCard> & { kind: string; calc: string }): DateCard => ({ announced: false, expected: false, in_table: true, holidays: [], sites: [], fix: [], ...c });

/** Ali's "Change" or a choice he tapped: the amount as plain digits ("1500", "1.5") and two codes. */
export interface MoneyFix { amount: string; from: string; to: string }
export interface MoneyChoice { kind: "amount" | "from" | "to" | string; fix: MoneyFix }
/** One rate used: 1 from = rate to; back: used the other way (÷). */
export interface MoneyHop { from: string; to: string; rate: string; back: boolean }
/** Worked out in Rust (src-tauri/src/money_turn.rs): the screen only draws it. */
export interface MoneyCard {
  amount_text: string; amount: string; from: string; to: string; value: string; rate: string;
  hops: MoneyHop[]; route: "direct" | "opposite" | "via_usd" | string; source: string; updated: string;
  second?: string | null; old: boolean; read: string; by: "model" | "code" | "ali" | string; others: MoneyChoice[];
  /** U1 bank line: an Egyptian bank's buy/sell for 1 `foreign` in EGP, and Ali's amount at both (Rust's numbers). */
  bank?: MoneyBank | null;
}
export interface MoneyBank { site: string; foreign: string; buy: string; sell: string; low: string; high: string }
export interface MoneyAsk { why: "amount" | "currency" | "target" | "unsure" | string; word: string; choices: MoneyChoice[] }

/** Ali's answer to the web card: search exactly these lines, or answer without internet. */
export type WebChoice = { kind: "search"; queries: string[] } | { kind: "no_web" };

/** Listen to the answer's events; returns a function that stops listening. */
export async function onChat(cb: (e: ChatEvent) => void): Promise<() => void> {
  if (inTauri()) return listen<ChatEvent>("chat", (e) => cb(e.payload));
  previewListeners.push(cb);
  return () => { previewListeners = previewListeners.filter((x) => x !== cb); };
}

/** One chat on the laptop and the phone (Ali, 2026-12-08): the phone added a turn to chat `id`. */
export async function onChatsChanged(cb: (id: string) => void): Promise<() => void> {
  if (inTauri()) return listen<{ id: string }>("chats_changed", (e) => cb(e.payload.id));
  previewChanged.push(cb);
  return () => { previewChanged = previewChanged.filter((x) => x !== cb); };
}
let previewChanged: ((id: string) => void)[] = [];
/** Preview and tests: the phone adds a turn to a chat. */
export function previewPhoneTurn(id: string, user: string, answer: string) {
  const c = previewChats.find((x) => x.id === id);
  if (!c) return;
  c.turns.push({ user, answer } as SavedTurn);
  c.updated_ms = Date.now();
  previewChanged.forEach((f) => f(id));
}

/** Today's date on this laptop's clock, in its own time zone: "2026-12-04". */
export function today(d = new Date()): string {
  const p = (n: number) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())}`;
}

/** The laptop's clock as Ali sees it: "2026-12-04 10:42" (for "opened at" under web sources). */
export function clock(d = new Date()): string {
  const p = (n: number) => String(n).padStart(2, "0");
  return `${today(d)} ${p(d.getHours())}:${p(d.getMinutes())}`;
}

/** R2 + R6: how deep to search (Ali's tap, this question only; undefined = Auto) and "Search again now". */
export type Depth = "speed" | "balanced" | "deep";
export interface SendOpts { /** TR-U3: recordings already written out, asked about again. */ hear?: string[]; depth?: Depth; refresh?: boolean; /** Ali's money button, this question only. */ money?: MoneyFix; /** DOC-U5: the chips in the type box go with this message. */ attach?: boolean; /** R-U3: this model for this question only. */ model?: string }

export async function sendChat(text: string, web?: WebChoice, opts: SendOpts = {}): Promise<void> {
  if (inTauri()) return invoke("chat_send", { text, hasImage: false, today: today(), clock: clock(), web: web ?? null, depth: opts.depth ?? null, refresh: opts.refresh ?? false, money: opts.money ?? null, attach: opts.attach ?? false, model: opts.model ?? null, hear: opts.hear ?? null });
  const files = opts.attach ? previewTake() : [];
  return previewAnswer(text, web, opts, files);
}

// ---- Settings → Internet: saved searches (R6) and the meaning model (R3) ----
export interface SavedInfo { count: number; bytes: number }
let previewSaved: SavedInfo = { count: 23, bytes: 4_300_000 };
export async function savedInfo(): Promise<SavedInfo> {
  if (inTauri()) return invoke<SavedInfo>("web_saved_info");
  return { ...previewSaved };
}
/** Moves the saved folder to the trash folder (a backup). The screen asks first. */
export async function savedTrash(): Promise<SavedInfo> {
  if (inTauri()) return invoke<SavedInfo>("web_saved_trash", { when: clock().replace(" ", "_") });
  previewSaved = { count: 0, bytes: 0 };
  return { ...previewSaved };
}
export interface MeaningRow { id: string; name: string; size_mb: number; licence: string; state: string; have_mb: number; eta_s: number | null; error: string }
let previewMeaning: MeaningRow = { id: "meaning", name: "multilingual-e5-small Q8_0", size_mb: 127, licence: "MIT", state: "missing", have_mb: 0, eta_s: null, error: "" };
export async function meaningView(): Promise<MeaningRow | null> {
  if (inTauri()) return invoke<MeaningRow | null>("meaning_view");
  return { ...previewMeaning };
}
/** Ali said yes in the screen's question first (size, source, licence). */
export async function meaningDownload(): Promise<void> {
  if (inTauri()) return invoke("meaning_download");
  previewMeaning = { ...previewMeaning, state: "downloading", have_mb: 40, eta_s: 20 };
}
export async function meaningPause(): Promise<void> {
  if (inTauri()) { await invoke("meaning_download_pause"); return; }
  previewMeaning = { ...previewMeaning, state: "paused" };
}

// ---- Settings → Internet (src-tauri/src/web_turn.rs): one switch. The search is free, no key. ----
export interface WebSettings { auto: boolean }
let previewWeb: WebSettings = { auto: false };

export async function getWebSettings(): Promise<WebSettings> {
  if (inTauri()) return invoke<WebSettings>("web_settings");
  return { ...previewWeb };
}

export async function setWebAuto(on: boolean): Promise<WebSettings> {
  if (inTauri()) return invoke<WebSettings>("web_set_auto", { on });
  previewWeb = { auto: on };
  return { ...previewWeb };
}

// ---- Settings → Dates (src-tauri/src/date_turn.rs): calendar, Egypt's month fixes, the Hijri line (U3, U6) ----
export interface DateSettings { calc: "uq" | "tab" | string; hijri_line: boolean; fixes: { year: number; month: number; offset: number }[] }
export interface MonthRow { year: number; month: number; start: string; offset: number | null }
export interface DatesView {
  settings: DateSettings; today_uq: [number, number, number] | null; today_tab: [number, number, number] | null;
  /** today by the chosen calendar with Ali's fixes */
  today_mine: [number, number, number] | null; today_announced: boolean; months: MonthRow[];
}
// Preview only: the real engine's answers for 5 Dec 2026 (Umm al-Qura 25, tabular 24 Jumada al-Akhirah 1448),
// and the real neighbour months each fix moves, copied from Rust (tests/date_turn.rs checks the same numbers).
const PREVIEW_PLANS: Record<string, [number, number][]> = {
  "6:-1": [[6, -1]], "6:1": [[6, 1], [5, 1], [4, 1], [7, 1]], "7:-1": [[7, -1], [6, -1], [8, -1], [9, -1]],
  "7:1": [[7, 1]], "8:-1": [[8, -1], [9, -1]], "8:1": [[8, 1], [7, 1]],
};
let previewDates: DateSettings = { calc: "uq", hijri_line: false, fixes: [] };
function previewView(): DatesView {
  const off = (m: number) => previewDates.fixes.find((f) => f.year === 1448 && f.month === m)?.offset ?? null;
  const tab = previewDates.calc === "tab";
  const starts = tab ? ["2026-11-12", "2026-12-11", "2027-01-10"] : ["2026-11-11", "2026-12-10", "2027-01-09"];
  const base = tab ? 24 : 25;
  return {
    settings: { ...previewDates, fixes: [...previewDates.fixes] }, today_uq: [1448, 6, 25], today_tab: [1448, 6, 24],
    today_mine: [1448, 6, base - (off(6) ?? 0)], today_announced: off(6) != null,
    months: [6, 7, 8].map((m, k) => ({ year: 1448, month: m, start: starts[k], offset: off(m) })),
  };
}
function previewPlan(year: number, month: number, offset: number | null): FixChange[] | string {
  if (offset === null || offset === 0) return [{ year, month, offset }];
  const p = year === 1448 && !previewDates.fixes.some((f) => f.month !== month) ? PREVIEW_PLANS[`${month}:${offset}`] : undefined;
  return p ? p.map(([m, o]) => ({ year, month: m, offset: o })) : "month";
}
function previewApply(ch: FixChange[]) {
  for (const c of ch) {
    previewDates.fixes = previewDates.fixes.filter((f) => !(f.year === c.year && f.month === c.month));
    if (c.offset !== null) previewDates.fixes.push({ year: c.year, month: c.month, offset: c.offset });
  }
  previewDates.fixes.sort((a, b) => a.year - b.year || a.month - b.month);
}
export async function datesView(): Promise<DatesView> {
  if (inTauri()) return invoke<DatesView>("dates_view", { today: today() });
  return previewView();
}
/** Returns the view and any of Ali's fixes that no longer fit the new calendar (removed, named on screen). */
export async function datesSetCalc(calc: "uq" | "tab"): Promise<[DatesView, DateSettings["fixes"]]> {
  if (inTauri()) return invoke("dates_set_calc", { calc, today: today() });
  const dropped = previewDates.fixes;
  previewDates = { ...previewDates, calc, fixes: [] };
  return [previewView(), dropped];
}
export async function datesSetLine(on: boolean): Promise<DatesView> {
  if (inTauri()) return invoke<DatesView>("dates_set_line", { on, today: today() });
  previewDates = { ...previewDates, hijri_line: on };
  return previewView();
}
/** What a fix would change, saving nothing: the screen asks Ali before moving a neighbour month. */
export async function datesPlanFix(year: number, month: number, offset: number | null): Promise<FixChange[]> {
  if (inTauri()) return invoke<FixChange[]>("dates_plan_fix", { year, month, offset });
  const p = previewPlan(year, month, offset);
  if (typeof p === "string") throw p;
  return p;
}
export async function datesSetFix(year: number, month: number, offset: number | null): Promise<[DatesView, FixChange[]]> {
  if (inTauri()) return invoke("dates_set_fix", { year, month, offset, today: today() });
  const p = previewPlan(year, month, offset);
  if (typeof p === "string") throw p;
  previewApply(p);
  return [previewView(), p];
}
/** The card's "Use Egypt's date": the laptop then says Egypt's date `hijri` today. */
export async function datesUseEgypt(hijri: [number, number, number]): Promise<[DatesView, FixChange[]]> {
  if (inTauri()) return invoke("dates_use_egypt", { hijri, today: today() });
  const p = hijri[1] === 6 && hijri[2] === 24 ? previewPlan(1448, 6, 1) : "month";
  if (typeof p === "string") throw p;
  previewApply(p);
  return [previewView(), p];
}

// Preview only: the real engine's cards for Ali's own examples on the approved page (5 Dec 2026, Umm al-Qura).
// The web result (two sites, "24") is an example, as on the approved page.
const PREVIEW_HOL_2027: HolidayRow[] = [
  ["2027-01-07", "coptic_christmas", "fixed"], ["2027-01-25", "jan25", "fixed"], ["2027-03-09", "fitr", "moon"], ["2027-03-10", "fitr", "moon"],
  ["2027-03-11", "fitr", "moon"], ["2027-04-25", "sinai", "fixed"], ["2027-05-01", "labour", "fixed"], ["2027-05-03", "sham", "easter"],
  ["2027-05-15", "arafat", "moon"], ["2027-05-16", "adha", "moon"], ["2027-05-17", "adha", "moon"], ["2027-05-18", "adha", "moon"],
  ["2027-06-06", "new_year", "moon"], ["2027-06-30", "jun30", "fixed"], ["2027-07-23", "jul23", "fixed"], ["2027-08-14", "mawlid", "moon"],
  ["2027-10-06", "armed_forces", "fixed"],
].map(([date, code, kind]) => ({ date, code, kind }));
function previewDate(text: string, web?: WebChoice): ((emit: (e: ChatEvent) => void) => Promise<void>) | null {
  const ar = /[؀-ۿ]/.test(text);
  const isToday = /(النهارده|اليوم|انهارده).*هجري|هجري.*(النهارده|اليوم)|hijri.*today|today.*hijri/i.test(text);
  let card: DateCard | null = null;
  let why = "hijri";
  if (isToday) {
    if (!web && !previewWeb.auto) {
      return async (emit) => {
        emit({ kind: "web_ask", reason: "hijri_today", understood: "", queries: [HIJRI_QUERY], clean: [], private: [] });
      };
    }
    const fixed = previewDates.fixes.some((f) => f.year === 1448 && f.month === 6);
    if (web?.kind === "no_web") {
      const off = previewDates.fixes.find((f) => f.year === 1448 && f.month === 6)?.offset ?? 0;
      card = fullCard({ kind: "today", greg: "2026-12-05", hijri: [1448, 6, 25 - off], calc: previewDates.calc, announced: fixed, days_from_today: 0, source: "laptop", why: web?.kind === "no_web" ? "no_web" : "" });
      why = "hijri_laptop";
    } else if (/offline|بدون نت/.test(text)) {
      card = fullCard({ kind: "today", greg: "2026-12-05", hijri: [1448, 6, 25], calc: "uq", days_from_today: 0, source: "laptop", why: "offline" });
      why = "hijri_laptop";
    } else {
      // after "Use Egypt's date" the laptop agrees with the web: no difference line, no button
      card = fullCard({ kind: "today", greg: "2026-12-05", hijri: [1448, 6, 24], calc: "uq", days_from_today: 0, source: "web", sites: ["dar-alifta.org", "ahram.org.eg"], laptop: fixed ? null : [1448, 6, 25],
        fix: fixed ? [] : PREVIEW_PLANS["6:1"].map(([m, o]) => ({ year: 1448, month: m, offset: o })) });
      why = "hijri_web";
    }
  } else if (/رمضان.*1448|رمضان.*١٤٤٨|ramadan.*1448/i.test(text)) {
    card = fullCard({ kind: "to_greg", greg: "2027-02-08", hijri: [1448, 9, 1], calc: "uq", expected: true, days_from_today: 65 });
  } else if (/العيد الصغير|عيد الفطر|eid al-fitr/i.test(text)) {
    card = fullCard({ kind: "when", greg: "2027-03-09", last: "2027-03-11", hijri: [1448, 10, 1], calc: "uq", expected: true, days_from_today: 94, event: "fitr" });
  } else if (/إجازات|اجازات|holidays/i.test(text) && /2027|٢٠٢٧/.test(text)) {
    card = fullCard({ kind: "holidays", calc: "uq", year: 2027, holidays: PREVIEW_HOL_2027 });
  } else if (/(يوم شغل|working days)/i.test(text) && /(مارس|march)/i.test(text)) {
    card = fullCard({ kind: "working", calc: "uq", expected: true, holidays: PREVIEW_HOL_2027.filter((h) => h.code === "fitr"), count: 20, without: 23, from: "2027-03-01", to: "2027-03-31" });
  }
  if (!card) return null;
  const c = card;
  return async (emit) => {
    emit({ kind: "plan", job: "Tool", sure: true, model: "calendar", why, unload: [] });
    if (c.source === "web") { emit({ kind: "web_step", step: "search", detail: HIJRI_QUERY }); await new Promise((r) => setTimeout(r, 300)); }
    emit({ kind: "date", card: c });
    const line = ar ? "(معاينة) التاريخ في الكارت" : "(preview) the date is in the card";
    emit({ kind: "token", text: line });
    previewKeep({ user: text, answer: line, thinking: "", job: "Tool", model: "calendar", why, finish: "stop", first_ms: 3, total_ms: 3, load_ms: 0, ask: null, date: c });
    emit({ kind: "done", model: "calendar", finish: "stop", first_ms: 3, total_ms: 3, load_ms: 0 });
  };
}

export async function stopChat(): Promise<void> {
  if (inTauri()) await invoke("chat_stop");
  else previewStop = true;
}

export async function clearChat(): Promise<void> {
  if (inTauri()) await invoke("chat_clear");
  else previewCurrent = null;
}

// ---- Saved chats (src-tauri/src/chats.rs): one file per chat, on this laptop only ----
/** TR-U2: a recording written out for a chat message (src-tauri transcriber_desk::Heard). */
export interface Heard { id: string; name: string; seconds: number; lines: Line[]; names: Record<string, string>; model: string; cut_short: boolean }

export interface SavedTurn {
  /** TR-U2: recordings sent with this message, written out. */
  heard?: Heard[];
  user: string; answer: string; thinking: string; job: string; model: string; why: string; finish: string;
  first_ms: number | null; total_ms: number; load_ms: number; ask: [string, string] | null;
  /** R-U3: the big brain offered instead (null = it answered). */
  other?: string | null;
  /** T2: step 1 (the big brain's work) and code's check of Jais's reply. */
  think?: { model: string; load_ms: number; text: string } | null; writer?: string;
  money?: MoneyCard | null; money_ask?: MoneyAsk | null; date?: DateCard | null;
  skills?: { step: string; name: string; detail: string }[]; skill_made?: [string, string, string] | null;
  tools?: ToolNote[]; tool_check?: ToolCheck | null; using?: UsingChip | null;
  /** DOC-U5 (U6): the files and folders given with this message (names only). */
  files?: AttachView[];
  /** L-U3: "📘 Used N of your corrections". */
  corrections?: [number, string][]; corrections_fixed?: boolean;
  /** LIB-U1–U6: the library this answer read, and its 📖 citations as code checked them. */
  library?: LibUse | null; citations?: Citations | null;
  web?: { query: string; at: string; sources: Source[]; failed: string | null; understood?: string; depth?: string; steps?: [string, string][]; checked?: CheckedNum[]; cites?: CheckedCite[]; copies?: [number, number][]; saved?: SavedFrom | null } | null;
}
export interface SavedChat { id: string; title: string; created_ms: number; updated_ms: number; turns: SavedTurn[]; /** Organizer: "" or one of PROJECT_IDS */ project?: string }
export interface ChatRow { id: string; title: string; updated_ms: number; turns: number; project?: string }

/** Newest first; with a query, only matching chats (Arabic spelling variants match too). */
export async function listChats(query = ""): Promise<ChatRow[]> {
  if (inTauri()) return invoke<ChatRow[]>("chat_list", { query });
  const q = query.trim().toLowerCase();
  return previewChats
    .filter((c) => !q || [c.title, ...c.turns.flatMap((t) => [t.user, t.answer])].join(" ").toLowerCase().includes(q))
    .map((c) => ({ id: c.id, title: c.title, updated_ms: c.updated_ms, turns: c.turns.length, project: c.project ?? "" }))
    .sort((a, b) => b.updated_ms - a.updated_ms);
}

export async function openChat(id: string): Promise<SavedChat> {
  if (inTauri()) return invoke<SavedChat>("chat_open", { id });
  const c = previewChats.find((x) => x.id === id);
  if (!c) throw new Error("NotFound");
  previewCurrent = c.id;
  return c;
}

export async function currentChat(): Promise<string | null> {
  if (inTauri()) return invoke<string | null>("chat_current");
  return previewCurrent;
}

/** Moves the chat to the trash folder (kept as a backup). The screen asks first. */
export async function trashChat(id: string): Promise<void> {
  if (inTauri()) return invoke("chat_trash", { id });
  previewChats = previewChats.filter((c) => c.id !== id);
  if (previewCurrent === id) previewCurrent = null;
}

/** Organizer (U10–U11): new name (cleaned by the same rule in Rust, chats.rs clean_title); the saved name comes back. */
export async function renameChat(id: string, title: string): Promise<string> {
  if (inTauri()) return invoke<string>("chat_rename", { id, title });
  const c = previewChats.find((x) => x.id === id);
  if (!c) throw new Error("NotFound");
  const t = title.replace(/[\u0000-\u001f\u007f]/g, " ").split(/\s+/).filter((w) => /[^\u200b-\u200f\u202a-\u202e\u2066-\u2069\ufeff]/.test(w)).join(" ").slice(0, 60);
  if (!t) throw new Error("Empty");
  c.title = t;
  return t;
}
/** Organizer: put a chat in a project ("" = no project). */
export async function moveChat(id: string, project: string): Promise<void> {
  if (inTauri()) return invoke("chat_move", { id, project });
  const c = previewChats.find((x) => x.id === id);
  if (!c) throw new Error("NotFound");
  c.project = project;
}

let previewChats: SavedChat[] = [];
let previewCurrent: string | null = null;

/** Preview only: keep the preview's own turns as chats, the way the app saves real ones. */
function previewKeep(turn: SavedTurn) {
  let c = previewChats.find((x) => x.id === previewCurrent);
  if (!c) {
    c = { id: "p" + (previewChats.length + 1), title: turn.user.split(/\s+/).join(" ").trim().slice(0, 60), created_ms: Date.now(), updated_ms: Date.now(), turns: [] };
    previewChats.push(c);
    previewCurrent = c.id;
  }
  c.turns.push(turn);
  c.updated_ms = Date.now();
}

let previewListeners: ((e: ChatEvent) => void)[] = [];
let previewStop = false;

// Preview only (outside the app): a rough stand-in for the Rust detectors, so the web cards can be seen.
// The real decision is made in Rust (engine/src/web.rs), tested on 10,000+ cases.
/** Markdown preview (Ali 2026-12-10 "i want it like claude"): an answer with headings, bold, a list and a table,
 *  drawn by markdown.tsx like the real model's answers. Public facts only (karat = parts of gold in 24). */
const PREVIEW_MD_ANSWER = "## Gold karats\n\nA **karat** says how many parts of 24 are pure gold.\n\n| Karat | Pure gold | Used for |\n|---|---:|---|\n| **24** | 99.9% | Bars and coins |\n| **21** | 87.5% | Egyptian jewellery |\n| **18** | 75.0% | Fine jewellery |\n\n### How to read it\n\n1. **21 ÷ 24 = 0.875**, so 21 karat is 87.5% gold.\n2. The rest is *copper or silver*, which makes it harder.\n\n- Higher karat: softer, more yellow\n- Lower karat: stronger, cheaper\n\n> This is a preview answer. The real answer comes from the model on your laptop.";
const PREVIEW_WEB = /دولار|يورو|dollar|euro|weather|الجو|النهارده|today|latest|أحدث/i;
const PREVIEW_PRIVATE = /(?:\+?[0-9٠-٩][0-9٠-٩ ]{6,}[0-9٠-٩])|(?:(?:بـ ?)?[0-9٠-٩]{1,3}(?:[,٬][0-9٠-٩]{3})+(?: ?(?:جنيه|EGP))?)|حسن علام|Hassan Allam/g;

// Preview only (R4): Ali's own example, a used LTM 1100-4.2. Example pages, not real ones; the numbers
// agree with each other (the mid price is between the low and high ones).
const PREVIEW_PLAN = {
  en: ["used Liebherr LTM 1100-4.2 asking price", "Liebherr LTM 1100-4.2 data sheet", "LTM 1100-4.2 known problems", "mobile crane shipping and import to Egypt"],
  ar: ["سعر ونش ليبهير LTM 1100-4.2 مستعمل", "Liebherr LTM 1100-4.2 data sheet", "مشاكل LTM 1100-4.2 المعروفة", "شحن وجمارك ونش لمصر"],
};
const PREVIEW_DEEP_SOURCES: Source[] = [
  { title: "Liebherr LTM 1100-4.2, 2016 (preview example)", url: "https://www.mascus.example/ltm-1100-4-2", opened: true, kind: "market", date: "2026-11-02", level: "medium", why: ["kind:market", "date:2026-11-02", "agree:1"] },
  { title: "LTM 1100-4.2 for sale (preview example)", url: "https://truck1.example/ltm1100", opened: true, kind: "market", date: "2026-11-10", level: "medium", why: ["kind:market", "date:2026-11-10", "agree:1"] },
  { title: "Crane news: used 100 t cranes (preview example)", url: "https://cranenews.example/used-100t", opened: true, kind: "news", date: "2026-11-11", level: "medium", why: ["kind:news", "date:2026-11-11"] },
  { title: "LTM 1100-4.2 technical data (preview example)", url: "https://www.liebherr.example/ltm-1100-4-2.pdf", opened: true, kind: "maker", date: "2024-03-05", level: "high", why: ["kind:maker", "date:2024-03-05"] },
  { title: "Forum: LTM 1100 boom? (preview example)", url: "https://forum.example/t/ltm1100", opened: true, kind: "forum", date: "2019-06-01", level: "low", old: true, why: ["kind:forum", "date:2019-06-01", "old"] },
];
const PREVIEW_DEEP_ANSWER = {
  en: "In short: a used 2016 LTM 1100-4.2 is offered at about €410,000 [1][2]; check the crane hours and the LICCON log first.\n\n1. Price\nAsking price: €410,000 [1][2][3].\n\n2. Main boom\nThe main boom is 60 m [4]. The 4.2 has a 52 m boom [5] (forum, less reliable).\n\n3. Lifting capacity\nIt lifts 100 t [4].\n\n4. Not sure\nResale value drops 8 % a year [5].",
  ar: "باختصار: ونش LTM 1100-4.2 موديل 2016 مستعمل معروض بحوالي 410,000 € [1][2]؛ راجع ساعات الونش وسجل LICCON الأول.\n\n1. السعر\nسعر الطلب: 410,000 € [1][2][3].\n\n2. الذراع الأساسي\nالذراع الأساسي 60 م [4]. الـ 4.2 ذراعه 52 م [5] (منتدى، أقل ثقة).\n\n3. قوة الرفع\nبيرفع 100 طن [4].\n\n4. مش متأكد\nقيمة إعادة البيع بتقل 8 % في السنة [5].",
};
const PREVIEW_DEEP_CHECK: { numbers: CheckedNum[]; cites: Record<"en" | "ar", CheckedCite[]> } = {
  numbers: [{ shown: "410,000", sources: [1, 2, 3], sites: 2 }, { shown: "60", sources: [4], sites: 1 }, { shown: "100", sources: [4], sites: 1 }, { shown: "8", sources: [] }],
  cites: {
    en: [{ sentence: "The 4.2 has a 52 m boom [5] (forum, less reliable).", cited: [5], state: "other_thing", detail: "52|LTM1100-5.2" }, { sentence: "It lifts 100 t [4].", cited: [4], state: "qualifier_dropped", detail: "100|up_to" }, { sentence: "Resale value drops 8 % a year [5].", cited: [5], state: "number_missing", detail: "8" }],
    ar: [{ sentence: "الـ 4.2 ذراعه 52 م [5] (منتدى، أقل ثقة).", cited: [5], state: "other_thing", detail: "52|LTM1100-5.2" }, { sentence: "بيرفع 100 طن [4].", cited: [4], state: "qualifier_dropped", detail: "100|up_to" }, { sentence: "قيمة إعادة البيع بتقل 8 % في السنة [5].", cited: [5], state: "number_missing", detail: "8" }],
  },
};

// Preview only: example rates (not real ones), consistent with each other: 1 USD = 0.9213 EUR = 48.5021 EGP.
const PREVIEW_RATES: Record<string, string> = { "EUR>EGP": "52.645284", "USD>EUR": "0.921300", "USD>SAR": "3.750000" };
function previewMoney(text: string, fix?: MoneyFix): ((emit: (e: ChatEvent) => void, text: string) => Promise<void>) | null {
  const ar = /[؀-ۿ]/.test(text);
  // (preview only: "remember … 1,200 دينار" is a fact to keep, not a conversion; the real app asks the model)
  // (also preview only: a quote "عرض سعر … 1,200 دينار" is work for an assistant, not a conversion)
  const isMoney = fix || (!/remember|افتكر|عرض سعر|quote/i.test(text) && /1\.500|يورو.*جنيه|euro.*(pound|EGP)|دينار|ريال|riyal/i.test(text));
  if (!isMoney) return null;
  return async (emit) => {
    const via = !!fix ? fix.to === "SAR" : /ريال|riyal/i.test(text);
    if (!fix && /دينار/.test(text) && !/كويت/.test(text)) {
      emit({ kind: "plan", job: "Tool", sure: false, model: "money", why: "money_ask", unload: [] });
      const choices = ["KWD", "JOD", "BHD"].map((c) => ({ kind: "from", fix: { amount: "1500", from: c, to: "EGP" } }));
      emit({ kind: "money_ask", ask: { why: "currency", word: "دينار", choices } });
      const line = ar ? "«دينار» أنهي بلد؟ اختار:" : "Which “dinar” do you mean? Pick one:";
      emit({ kind: "token", text: line });
      previewKeep({ user: text, answer: line, thinking: "", job: "Tool", model: "money", why: "money_ask", finish: "stop", first_ms: 3, total_ms: 3, load_ms: 0, ask: null, money_ask: { why: "currency", word: "دينار", choices } });
      return emit({ kind: "done", model: "money", finish: "stop", first_ms: 3, total_ms: 3, load_ms: 0 });
    }
    emit({ kind: "plan", job: "Tool", sure: true, model: "money", why: fix ? "money_ali" : "money_model", unload: [] });
    emit({ kind: "web_step", step: "known", detail: "open.er-api.com" });
    await new Promise((r) => setTimeout(r, 300));
    const amount = fix ? fix.amount : via ? "100" : "1500";
    const card: MoneyCard = via
      ? { amount_text: fix ? "" : "100", amount: Number(amount).toLocaleString("en-US", { minimumFractionDigits: 2 }), from: "EUR", to: "SAR", value: amount === "100" ? "407.03" : (Math.round(Number(amount) / 0.9213 * 3.75 * 100) / 100).toLocaleString("en-US", { minimumFractionDigits: 2 }), rate: "4.0703",
          hops: [{ from: "USD", to: "EUR", rate: PREVIEW_RATES["USD>EUR"], back: true }, { from: "USD", to: "SAR", rate: PREVIEW_RATES["USD>SAR"], back: false }], route: "via_usd", source: "open.er-api.com", updated: "Fri, 05 Dec 2026 00:02:31 +0000", second: null, old: false, read: "", by: fix ? "ali" : "model", others: [] }
      : { amount_text: fix ? "" : "1.500", amount: fix?.amount === "1.5" ? "1.50" : "1,500.00", from: "EUR", to: "EGP", value: fix?.amount === "1.5" ? "78.97" : "78,967.93", rate: "52.6453",
          hops: [{ from: "EUR", to: "EGP", rate: PREVIEW_RATES["EUR>EGP"], back: false }], route: "direct", source: "open.er-api.com", updated: "Fri, 05 Dec 2026 00:02:31 +0000", second: "xe.com", old: /may be old|قديم/.test(text), read: fix ? "" : ar ? "سعر قطعة غيار، مش ١٫٥ يورو" : "a spare part price, not 1.5 euro", by: fix ? "ali" : "model",
          others: fix ? [] : [{ kind: "amount", fix: { amount: "1.5", from: "EUR", to: "EGP" } }],
          // preview example numbers (not a real bank's prices): 1,500 × 52.55 and × 52.75
          bank: { site: "nbe.com.eg", foreign: "EUR", buy: "52.55", sell: "52.75", low: fix?.amount === "1.5" ? "78.83" : "78,825.00", high: fix?.amount === "1.5" ? "79.13" : "79,125.00" } };
    emit({ kind: "money", card });
    const line = ar ? `${card.amount} ${card.from} = ${card.value} ${card.to}` : `${card.amount} ${card.from} = ${card.value} ${card.to}`;
    emit({ kind: "token", text: line });
    previewKeep({ user: text, answer: line, thinking: "", job: "Tool", model: "money", why: fix ? "money_ali" : "money_model", finish: "stop", first_ms: 300, total_ms: 300, load_ms: 0, ask: null, money: card });
    emit({ kind: "done", model: "money", finish: "stop", first_ms: 300, total_ms: 300, load_ms: 0 });
  };
}

/** Preview only: an example answer, played word by word, marked as a preview on screen. */
/** Preview only: questions searched before, with when (unix seconds), to show "saved … ago". */
const previewNotebook = new Map<string, number>();

// R preview: one model in memory at a time (like a full laptop), so a change of model is a switch.
// Load times are stand-ins (6.1 s Jais, 9.4 s brain) until the PX13 measures the real ones (R-U4).
let previewInMemory = "brain";
const PREVIEW_LOAD: Record<string, number> = { jais: 6100, brain: 9400 };
/** T2: true when the answer is two steps (an Egyptian question, no pick of Ali's): the brain thinks first. */
async function previewRoute(ar: boolean, opts: SendOpts, emit: (e: ChatEvent) => void): Promise<boolean> {
  const job = ar ? "EgyptianArabic" : "General";
  const two = ar && !opts.model;
  const model = opts.model ?? (ar && !two ? "jais" : "brain");
  const swap = model !== previewInMemory;
  emit({ kind: "plan", job, sure: true, model, why: opts.model ? "manual" : "best", unload: swap ? [previewInMemory] : [] });
  if (swap) { emit({ kind: "loading", model }); await new Promise((r) => setTimeout(r, 400)); previewInMemory = model; }
  emit({ kind: "route", model, job, load_ms: swap ? PREVIEW_LOAD[model] ?? 5000 : 0, other: two || model === "brain" ? null : "brain", step: two ? 1 : 0 });
  return two;
}

// T2 preview: Ali's own example (the Al-Sayer quote; the sums are code's, as in the mock-up)
const T2_WORK = "Subtotal 8,551.50 KWD. VAT 15% = 1,282.73. Total 9,834.23.\n10% off: 8,850.80 (you give 983.43).\nRESULT: total 9,834.23 KWD; with 10% off 8,850.80 KWD (you give 983.43).";
const T2_REPLY = "أهلاً يا فندم 🙏 إجمالي العرض ٩٬٨٣٤٫٢٣ دينار شامل الضريبة، ولو حابين خصم ١٠٪ يبقى ٨٬٨٥٠٫٨٠ دينار (يعني بنتنازل عن ٩٨٣٫٤٣). نأكد الحجز؟";
/** T2 step 1 → step 2 in the preview: the brain's work, the switch to Jais, then Jais's reply. */
async function previewTwoStep(text: string, emit: (e: ChatEvent) => void): Promise<[string, string]> {
  const mine = /خصم\s*(10|١٠)/.test(text);
  const work = mine ? T2_WORK : "Preview: the big brain's working shows here (the real one comes from the model on your laptop).\nRESULT: —";
  for (const w of work.split(/(?<= )/)) { if (previewStop) return ["", work]; await new Promise((r) => setTimeout(r, 15)); emit({ kind: "work", text: w, all: false }); }
  emit({ kind: "loading", model: "jais" }); await new Promise((r) => setTimeout(r, 400)); previewInMemory = "jais";
  emit({ kind: "route", model: "jais", job: "EgyptianArabic", load_ms: PREVIEW_LOAD.jais, other: null, step: 2 });
  return [mine ? T2_REPLY : "", work];
}

async function previewAnswer(text: string, web?: WebChoice, opts: SendOpts = {}, files: AttachView[] = []): Promise<void> {
  const ar = /[؀-ۿ]/.test(text);
  const emit = (e: ChatEvent) => previewListeners.forEach((l) => l(e));
  previewStop = false;
  const typed = text.split(/\s+/).filter(Boolean).join(" ");
  let searched: { query: string; at: string; sources: Source[]; understood: string; steps: [string, string][] } | null = null;
  const understood = ar ? "عايز تعرف: " + typed.slice(0, 50) : "You want to know: " + typed.slice(0, 50);
  const lines = ar ? [typed, "dollar rate Egypt today"] : [typed, "سعر الدولار في مصر النهارده"];
  // U2 preview: a Deep question shows the plan first (the real plan comes from the model, checked by code)
  if (!web && opts.depth === "deep") {
    emit({ kind: "understood", text: understood, route: "search", deep: true, depth: "deep" });
    return emit({ kind: "web_ask", reason: "deep_plan", understood, queries: PREVIEW_PLAN[ar ? "ar" : "en"], clean: [], private: [] });
  }
  // DS2b preview: "when I'm doing X, use Y and answer Z" → the Save card (real: the model's save_assistant + Rust)
  if (!web && /when i'?m doing|لما (أ|ا)عمل/i.test(text)) {
    emit({ kind: "plan", job: ar ? "EgyptianArabic" : "General", sure: true, model: ar ? "jais" : "brain", why: "best", unload: [] });
    return previewSaveAssistant(text, emit, ar);
  }
  // U1–U6 preview: Ali's own example (the real reading, rate and maths are done in Rust)
  const pm = previewMoney(text, opts.money);
  if (pm) return pm(emit, text);
  const pd = previewDate(text, web);
  if (pd) return pd(emit);
  // TR-U2/U3 preview: Ali's examples from the approved page (the real writing-out is done by the speech model + Rust)
  if (/اكتبلي المكالمة|write out the call/i.test(text)) return previewHeard(emit, ar);
  if (/لخصلي الاجتماع|summari[sz]e the meeting/i.test(text)) return emit({ kind: "hear_later", ids: ["p2"], name: "Weekly meeting", seconds: 2890, text });
  const po = previewOwn(text, files);
  if (po) return po(emit);
  // LIB preview: Ali's example from the approved page (the real finding and checking are done by library.py + Rust)
  if (/outrigger|الأرجل|crane manual/i.test(text)) return previewLibrary(text, emit);
  if (!web && PREVIEW_WEB.test(text)) {
    const priv = text.match(PREVIEW_PRIVATE) ?? [];
    if (priv.length || !previewWeb.auto) {
      const clean = priv.length ? lines.map((l) => l.replace(PREVIEW_PRIVATE, " ").split(/\s+/).filter(Boolean).join(" ")) : [];
      const kinds = [...new Set(priv.map((p) => (/[,٬]/.test(p) ? "money" : /[A-Za-zء-ي]/.test(p) ? "name" : "phone")))].sort();
      emit({ kind: "understood", text: understood, route: "search", deep: false });
      return emit({ kind: "web_ask", reason: /الجو|weather/i.test(text) ? "weather" : "rate", understood, queries: lines, clean, private: kinds });
    }
    web = { kind: "search", queries: lines };
  }
  if (web?.kind === "search") {
    const depth = opts.depth ?? "balanced";
    emit({ kind: "understood", text: understood, route: "search", deep: depth === "deep", depth });
    emit({ kind: "searching", query: web.queries.join(" · "), reason: "rate", depth, picked: !!opts.depth, rounds: depth === "speed" ? 1 : depth === "deep" ? 5 : 3 });
    const key = web.queries.join(" · ");
    const before = opts.refresh ? undefined : previewNotebook.get(key);
    const steps: [string, string][] = before !== undefined
      ? [...web.queries.map((q): [string, string] => ["search", q]), ["meaning", "words:not_downloaded:2"]]
      : [...web.queries.map((q): [string, string] => ["search", q]), ["engines", "duckduckgo:8,yahoo:8|both:5|merged:11"], ["read", "example.com"], ["read", "example.org"], ["meaning", "words:not_downloaded:2"]];
    for (const [step, detail] of steps) {
      await new Promise((r) => setTimeout(r, 350));
      if (previewStop) return emit({ kind: "error", code: "stopped", detail: "" });
      emit({ kind: "web_step", step, detail });
    }
    const at = clock();
    const sources: Source[] = depth === "deep" ? PREVIEW_DEEP_SOURCES : [
      { title: ar ? "مصدر تجريبي (مش صفحة حقيقية)" : "Preview source (not a real page)", url: "https://example.com/preview-1", opened: true },
      { title: ar ? "مصدر تجريبي تاني" : "Another preview source", url: "https://www.example.org/preview-2", opened: true },
    ];
    const now = Math.floor(Date.now() / 1000);
    if (before !== undefined) emit({ kind: "web_saved", from_saved: 3, fetched: 0, oldest: before, stale: false });
    else { previewNotebook.set(key, now); emit({ kind: "web_saved", from_saved: 0, fetched: 3, oldest: 0, stale: false }); }
    emit({ kind: "sources", query: web.queries.join(" · "), at, sources });
    searched = { query: web.queries.join(" · "), at, sources, understood, steps };
  }
  const two = await previewRoute(ar, opts, emit);
  const [t2Reply, t2Work] = two ? await previewTwoStep(text, emit) : ["", ""];
  // DS2c preview: the app picks the assistant from Ali's "used when" words (real: assistants_store.rs pick)
  const usingChip = searched ? null : await previewAssistantStep(text, emit);
  previewLookFirst = usingChip?.theme ?? ""; // DS3b: the assistant's look is the first of the three
  // K-U2/K-U3 preview: the skill steps the real model + Rust would show (the real pick is the model's, checked by code)
  const makeSkill = !searched && /make a (new )?skill|save this way as a skill|اعمل مهارة|احفظ الطريقة/i.test(text);
  // SK-U3 preview: "Not this skill" leaves the skill out of this question only
  const skip = previewTakeSkip();
  const quote = !searched && !makeSkill && /عرض سعر|quot/i.test(text) && !skip.includes("crane-quotation");
  const skillSteps: { step: string; name: string; detail: string }[] = [...skip.map((name) => ({ step: "skipped", name, detail: "" })), ...(makeSkill ? [{ step: "read", name: "skill-creator", detail: "" }]
    : quote ? [{ step: "read", name: "crane-quotation", detail: "" }, { step: "file", name: "crane-quotation", detail: "Price list.xlsx" }] : [])];
  for (const st of skillSteps) { await new Promise((r) => setTimeout(r, 250)); emit({ kind: "skill", ...st }); }
  // X-AI / M-AI preview: the tools the real model calls itself (the real maths is SymPy, checked by code)
  const pc = !searched && !makeSkill && !quote ? previewCode(text) : null;
  const pt: PreviewRun | null = !searched && !makeSkill && !quote && !pc ? previewDiscount(text) ?? previewCorr(text) ?? previewTools(text, ar) : pc ? await pc(emit) : null;
  for (const [phase, note] of pt?.events ?? []) { await new Promise((r) => setTimeout(r, 250)); if (phase === "call" && note === pt?.events[0][1] && pt.check) emit({ kind: "checking" }); emit({ kind: "tool", phase, note }); }
  const deep = !!searched && opts.depth === "deep";
  const words = (t2Reply ? t2Reply : pt ? pt.answer : makeSkill ? PREVIEW_CREATOR[ar ? "ar" : "en"] : quote ? (ar ? "ده رد تجريبي في المعاينة باستخدام مهارة عرض سعر الونش. الرد الحقيقي هييجي من الموديل على اللابتوب." : "This is a preview answer using the crane-quotation skill. The real answer comes from the model on your laptop.") : deep ? PREVIEW_DEEP_ANSWER[ar ? "ar" : "en"] : searched
    ? (ar ? "ده رد تجريبي في المعاينة: السعر 48.50 [1] و 12.27 [2]. الرد الحقيقي هييجي من الموديل على اللابتوب." : "This is a preview answer: the rate is 48.50 [1] and 12.27 [2]. The real answer comes from the model on your laptop.")
    : /gold karat|عيارات الدهب/i.test(text) ? PREVIEW_MD_ANSWER
    : (ar ? "ده رد تجريبي في المعاينة. الرد الحقيقي هييجي من الموديل على اللابتوب." : "This is a preview answer. The real answer comes from the model on your laptop.")).split(/(?<= )/);
  const t0 = performance.now();
  let first: number | null = null;
  let said = "";
  for (const w of pt?.check ? [] : words) { // held while checked (like the real app)
    if (previewStop) break;
    await new Promise((r) => setTimeout(r, 40));
    first ??= Math.round(performance.now() - t0);
    said += w;
    emit({ kind: "token", text: w });
  }
  const total = Math.round(performance.now() - t0);
  // preview of the number check: 48.50 is "in" source 1, 12.27 in none (the real check is code in Rust)
  const checked: CheckedNum[] = deep ? PREVIEW_DEEP_CHECK.numbers : searched ? [{ shown: "48.50", sources: [1], sites: 1 }, { shown: "12.27", sources: [] }] : [];
  const cites = deep ? PREVIEW_DEEP_CHECK.cites[ar ? "ar" : "en"] : [];
  const copies: [number, number][] = deep ? [[3, 2]] : [];
  if (checked.length && !previewStop) emit({ kind: "checked", numbers: checked, cites, copies });
  if (pt?.check && !previewStop) {
    await new Promise((r) => setTimeout(r, 300));
    said = pt.check.verdict === "fixed" ? pt.check.fix ?? "" : pt.answer;
    first = Math.round(performance.now() - t0);
    emit({ kind: "token", text: said });
    emit({ kind: "tool_check", check: pt.check });
  }
  if (pt?.corrections && !previewStop) emit({ kind: "corrections", ...pt.corrections });
  if (two && !previewStop) emit({ kind: "writer", state: "ok" });
  const made = makeSkill && !previewStop ? PREVIEW_MADE : null;
  if (made) emit({ kind: "skill_made", name: "crane-daily-check", description: made.split("\n")[2].slice(13), text: made });
  previewKeep({ ...(pt?.corrections ? { corrections: pt.corrections.used, corrections_fixed: pt.corrections.fixed } : {}), using: usingChip, tools: pt?.events.filter(([p]) => p === "done").map(([, n]) => n) ?? [], tool_check: pt?.check ?? null, skills: skillSteps, skill_made: made ? ["crane-daily-check", made.split("\n")[2].slice(13), made] : null, user: text, answer: said, thinking: "", job: ar ? "EgyptianArabic" : "General", model: ar && !opts.model ? "jais" : opts.model ?? "brain", why: opts.model ? "manual" : "best", finish: previewStop ? "stopped_by_you" : "stop", first_ms: first, total_ms: total, load_ms: two ? PREVIEW_LOAD.jais : 0, ask: null, ...(two ? { think: { model: "brain", load_ms: 0, text: t2Work }, writer: "ok" } : {}), web: searched && { ...searched, failed: null, checked, cites, copies, depth: opts.depth ?? "balanced" } });
  emit({ kind: "done", model: ar && !opts.model ? "jais" : opts.model ?? "brain", finish: previewStop ? "stopped_by_you" : "stop", first_ms: first, total_ms: total, load_ms: two ? PREVIEW_LOAD.jais : 0 });
}

/** DS2c preview: a simpler word match than Rust's (whole words, any capitals); two equal → Ali is asked. */
async function previewAssistantStep(text: string, emit: (e: ChatEvent) => void): Promise<UsingChip | null> {
  const choice = asst.previewChoice;
  const list = (await asst.listAssistants()).filter((a) => a.on);
  if (choice === null) return null;
  let a = choice ? list.find((x) => x.id === choice) : undefined;
  let how = "chosen";
  if (!a) {
    const low = " " + text.toLowerCase().replace(/[^\p{L}\p{N}]+/gu, " ") + " ";
    const fit = (x: asst.Assistant) => x.used_when.filter((w) => low.includes(" " + w.toLowerCase().replace(/[^\p{L}\p{N}]+/gu, " ").trim())).reduce((n, w) => n + w.split(/\s+/).length, 0);
    const scored = list.map((x) => [fit(x), x] as const).filter(([n]) => n > 0).sort((p, q) => q[0] - p[0]);
    if (!scored.length) return null;
    const top = scored.filter(([n]) => n === scored[0][0]).map(([, x]) => x);
    if (top.length > 1) {
      const pick = await new Promise<string | null>((res) => { asst.setPreviewAssistantAnswer(res); emit({ kind: "assistant_ask", id: 1, options: top.slice(0, 3).map((x) => [x.id, x.name]) }); });
      asst.setPreviewAssistantAnswer(null);
      a = top.find((x) => x.id === pick);
      how = "asked";
      if (!a) return null;
    } else { a = top[0]; how = "auto"; }
  }
  const chip = { id: a.id, name: a.name, theme: a.theme, how };
  emit({ kind: "using", chip });
  return chip;
}

/** DS2b preview: Ali's mock-up example → the Save card; Save keeps it in the preview list. */
async function previewSaveAssistant(text: string, emit: (e: ChatEvent) => void, ar: boolean): Promise<void> {
  const draft = { name: "Crane quotes · Gulf clients", theme: "nile", answers: "Formal Arabic, KWD with 3 decimals", used_when: ["quote", "عرض سعر", "Gulf clients", "عملاء الخليج"] };
  emit({ kind: "tool", phase: "call", note: { tool: "save_assistant", ok: false, input: draft.name, output: "" } });
  const facts: [string, string, string][] = [["name", draft.name, ""], ["theme", draft.theme, ""], ["answers", draft.answers, ""], ["used_when", draft.used_when.join(" · "), ""]];
  const yes = await new Promise<boolean>((res) => { previewCodeAnswer = res; emit({ kind: "code_ask", ask: { id: 7, why: "assistant", purpose: draft.name, code: "", files: [], facts } }); });
  previewCodeAnswer = null;
  const mine = previewCardEdit ?? draft;
  previewCardEdit = null;
  const r = yes ? await asst.addAssistant({ ...mine, id: "", on: true, uses: 0, created_ms: Date.now() }) : null;
  const note: ToolNote = yes && r && "ok" in r ? { tool: "save_assistant", ok: true, input: mine.name, output: "saved", group: r.ok } : { tool: "save_assistant", ok: true, input: draft.name, output: "not_now" };
  emit({ kind: "tool", phase: "done", note });
  const said = note.output === "saved" ? (ar ? `تمام، حفظت المساعد «${mine.name}». هستخدمه لوحدي لما تكتب كلمة من كلماته (معاينة).` : `Saved “${mine.name}”. I'll use it by myself when your message has one of its words (preview).`) : (ar ? "تمام، مش هحفظه (معاينة)." : "OK, not saved (preview).");
  emit({ kind: "token", text: said });
  previewKeep({ tools: [note], tool_check: null, user: text, answer: said, thinking: "", job: ar ? "EgyptianArabic" : "General", model: ar ? "jais" : "brain", why: "best", finish: "stop", first_ms: 40, total_ms: 80, load_ms: 0, ask: null, web: null });
  emit({ kind: "done", model: ar ? "jais" : "brain", finish: "stop", first_ms: 40, total_ms: 80, load_ms: 0 });
}
/** DS2b "Change" in the preview: Ali's own fields (the app sends them to Rust instead). */
export let previewCardEdit: { name: string; theme: string; answers: string; used_when: string[] } | null = null;
export const setPreviewCardEdit = (a: typeof previewCardEdit) => { previewCardEdit = a; };

/** X-AI / M-AI preview (Ali's examples): "solve x² − 25x + 150 = 0", "remember LTM 1100 day rate 1,200 KWD",
 *  and a wrong number the check catches ("…and 16"). Real answers: the model + SymPy + memory in Rust. */
/** L preview (Ali's example from the combined page): before a correction, the Grove GMK 900 rate comes out
 *  wrong (1,200 KWD); once Ali saved "850.5 KWD per day", a Grove question uses it, the maths is code's, and
 *  "📘 Used 1 of your corrections" shows. The real pick and check are code in Rust (corrections_store.rs). */
type PreviewRun = { events: ["call" | "done", ToolNote][]; answer: string; check?: ToolCheck; corrections?: { used: [number, string][]; fixed: boolean } };
function previewCorr(text: string): PreviewRun | null {
  if (!/grove/i.test(text)) return null;
  const fix = previewCorrections().find((c) => /grove/i.test(c.question) && /850[.,٫]5/.test(c.right));
  const days = Number((text.match(/\bfor\s+(\d+)\s*days?\b/i) ?? [])[1] ?? 0);
  if (!fix) return { events: [], answer: days ? `${days} days × 1,200 KWD = ${(days * 1200).toLocaleString("en-US")} KWD (preview).` : "The Grove GMK 900 day rate in Kuwait is 1,200 KWD (preview)." };
  const used: [number, string][] = [[fix.id, fix.question]];
  if (!days) return { events: [], answer: "850.5 KWD per day, from the Al-Sayer quote of 2 Dec.", corrections: { used, fixed: false } };
  const total = (days * 850.5).toLocaleString("en-US", { minimumFractionDigits: 2, maximumFractionDigits: 2 });
  const input = `${days}*850.5`;
  const md = { req: { op: "calc", expr: input }, understood: [input], answer: [total.replace(/,/g, "")], steps: [] };
  return {
    events: [["call", { tool: "maths", ok: false, input, output: "" }], ["done", { tool: "maths", ok: true, input, output: total.replace(/,/g, ""), kind: "exact", checked: true, maths: md }]],
    answer: `${days} days × 850.5 KWD = ${total} KWD.`,
    check: { numbers: 3, unknown: [], verdict: "ok" },
    corrections: { used, fixed: false },
  };
}

/** Q preview (Ali's example from the combined page): the laptop works out the total with the maths tool but
 *  gets the free-days saving wrong (2 × 1,200 is 2,400, not 2,600); code's check flags it, so the coral
 *  "Ask Claude?" line shows. The real check is code in Rust. */
function previewDiscount(text: string): PreviewRun | null {
  if (!/discount/i.test(text) || !/free days/i.test(text)) return null;
  const a = "5*1200 + 3*850.5", b = "8551.5*1.15";
  return {
    events: [
      ["call", { tool: "maths", ok: false, input: a, output: "" }], ["done", { tool: "maths", ok: true, input: a, output: "8551.5", kind: "exact", checked: true }],
      ["call", { tool: "maths", ok: false, input: b, output: "" }], ["done", { tool: "maths", ok: true, input: b, output: "9834.225", kind: "exact", checked: true }],
    ],
    answer: "The subtotal is 8,551.50 KWD and the total with VAT is 9,834.23 KWD. A 10 % discount saves 855.15 KWD; 2 free days save 2,600 KWD, so the free days look better, but I'm not sure about comparing the two offers.",
    check: { numbers: 5, unknown: ["855.15", "2,600"], verdict: "still_unknown" },
  };
}

function previewTools(text: string, ar: boolean): { events: ["call" | "done", ToolNote][]; answer: string; check?: ToolCheck } | null {
  if (/remember|افتكر/i.test(text)) {
    const fact = "LTM 1100 day rate in Kuwait: 1,200 KWD";
    return {
      events: [["call", { tool: "remember", ok: false, input: fact, output: "" }], ["done", { tool: "remember", ok: true, input: fact, output: "saved", group: "prices", memory_id: 1 }]],
      answer: ar ? "تمام، افتكرت إن سعر يوم الـ LTM 1100 في الكويت 1,200 دينار (ده عرض تجريبي)." : "Done: I'll remember the LTM 1100 day rate in Kuwait is 1,200 KWD (preview).",
    };
  }
  if (/x⁵|x\^5/i.test(text)) {
    const q = previewMaths({ op: "solve", expr: "x^5 - x + 1 = 0" })!;
    const input = "solve: x^5 - x + 1 = 0";
    return {
      events: [["call", { tool: "maths", ok: false, input, output: "" }], ["done", { tool: "maths", ok: true, input, output: q.detail.answer.join(" ; "), kind: q.kind, checked: q.checked, maths: q.detail }]],
      answer: "This equation has no exact formula, so the answer is a decimal: x ≈ -1.1673040 is its only real answer; the other 4 are complex (preview).",
      check: { numbers: 3, unknown: [], verdict: "ok" },
    };
  }
  if (!/solve|equation|حل|معادل|x²|x\^2/i.test(text)) return null;
  const input = "solve: x^2 - 25*x + 150 = 0";
  const wrong = /wrong|غلط/i.test(text);
  const md = previewMaths({ op: "solve", expr: "x^2 - 25x + 150 = 0" })!.detail;
  return {
    events: [["call", { tool: "maths", ok: false, input, output: "" }], ["done", { tool: "maths", ok: true, input, output: "x = 10 ; x = 15", kind: "exact", checked: true, maths: md }]],
    answer: wrong
      ? (ar ? "الحلول x = 10 و x = 16 (ده عرض تجريبي)." : "The answers are x = 10 and x = 16 (preview).")
      : (ar ? "المعادلة ليها حلّين: x = 10 و x = 15. عوّض بيهم: 10² − 25×10 + 150 = 0 ✓ (ده عرض تجريبي)." : "The equation has two answers: x = 10 and x = 15. Put them back: 10² − 25×10 + 150 = 0 ✓ (preview)."),
    check: wrong ? { numbers: 2, unknown: ["16"], verdict: "fixed", fix: ar ? "الحلول x = 10 و x = 15 (ده عرض تجريبي)." : "The answers are x = 10 and x = 15 (preview)." } : { numbers: 6, unknown: [], verdict: "ok" },
  };
}

/** C-AI preview (Ali's example: the average of three day rates, then a table saved as a file). The real
 *  code is written by the model and runs in the locked box in Rust. */
function previewCode(text: string): ((emit: (e: ChatEvent) => void) => Promise<{ events: ["call" | "done", ToolNote][]; answer: string; check?: ToolCheck }>) | null {
  if (/pays after|forget|انسى/i.test(text)) return previewMemory(text);
  if (/in notion/i.test(text)) return previewMcp();
  if (/supplier portal/i.test(text) && /request/i.test(text)) return previewSiteAct();
  if (/excel|xlsx|word|docx|pdf|powerpoint|pptx|ملف|عرض شرائح/i.test(text)) return previewFile(text);
  if (!/average|متوسط|run code|table|جدول/i.test(text)) return null;
  const save = /table|جدول|save|احفظ/i.test(text);
  const purpose = save ? "Make the day-rate table as rates.csv" : "Average of the three day rates";
  const code = save ? "rates = {'LTM 1100': 1200, 'GMK 5250': 1350, 'AC 100': 980}\nwith open('out/rates.csv', 'w') as f:\n    f.write('crane,day rate (KWD)\\n')\n    for k, v in rates.items():\n        f.write(f'{k},{v}\\n')\nprint(len(rates), 'rows')" : "rates = [1200, 1350, 980]\nprint(sum(rates) / len(rates))";
  return async (emit) => {
    const call: ToolNote = { tool: "run_code", ok: false, input: purpose, output: "" };
    emit({ kind: "checking" });
    emit({ kind: "tool", phase: "call", note: call });
    await new Promise((r) => setTimeout(r, 300));
    let saved: string[] = []; let notSaved: string[] = [];
    if (save) {
      const allow = await new Promise<boolean>((res) => { previewCodeAnswer = res; emit({ kind: "code_ask", ask: { id: 1, why: "save", purpose, code, files: [["rates.csv", 66]] } }); });
      previewCodeAnswer = null;
      if (allow) saved = ["C:\\Users\\Ali\\Documents\\Super App\\Code results\\rates.csv"]; else notSaved = ["rates.csv"];
    }
    const stdout = save ? "3 rows\n" : "1176.6666666666667\n";
    const done: ToolNote = { tool: "run_code", ok: true, input: purpose, output: saved.length ? "saved:1" : "ok", code: { code, stdout, stderr: "", exit: 0, timed_out: false, ms: 61, tries: 1, internet: false, saved, not_saved: notSaved } };
    return {
      events: [["done", done]],
      answer: save ? (saved.length ? "I made the table with 3 cranes and saved it as rates.csv in Documents › Super App › Code results (preview)." : "I made the table with 3 cranes, but didn't save it, as you said (preview).") : "The average day rate is 1176.67 KWD (preview).",
      check: { numbers: save ? 1 : 1, unknown: [], verdict: "ok" },
    };
  };
}

/** F-AI preview (Ali's example: LTM 1100 for 5 days at 1,200 KWD + Grove 3 days at 850.5, VAT 15 %). The numbers
 *  are what the real maker (app/sidecar/files/maker.py) worked out for this spec; the real file is made in Rust + Python. */
const PREVIEW_MONEY: [string, string, string][] = [["LTM 1100", "6,000", "D2"], ["Grove GMK", "2,551.50", "D3"], ["Subtotal", "8,551.50", "D4"], ["VAT 15%", "1,282.73", "D5"], ["Total", "9,834.23", "D6"]];
function previewFile(text: string) {
  const word = /word|docx/i.test(text);
  const pdf = /pdf/i.test(text);
  if (pdf) return previewPdf();
  if (/powerpoint|pptx|deck|slides|عرض شرائح/i.test(text)) return previewDeck();
  const name = word ? "Letter Al-Sayer.docx" : "Quote Al-Sayer.xlsx";
  return async (emit: (e: ChatEvent) => void) => {
    emit({ kind: "checking" });
    emit({ kind: "tool", phase: "call", note: { tool: "make_file", ok: false, input: name.replace(/\.\w+$/, ""), output: "" } });
    await new Promise((r) => setTimeout(r, 300));
    let allow = true;
    if (!word) {
      allow = await new Promise<boolean>((res) => { previewCodeAnswer = res; emit({ kind: "code_ask", ask: { id: 2, why: "money", purpose: name, code: "", files: [], money: PREVIEW_MONEY } }); });
      previewCodeAnswer = null;
    }
    const file: FileDetail = word
      ? { kind: "docx", name, path: "C:\\Users\\Ali\\Documents\\Super App\\" + name, size: 36922, formulas: 0, formulas_ok: 0, failed: [], money: [], rtl: true, template: "Adrighem letter.docx", tries: 1, office: "office_missing" }
      : { kind: "xlsx", name, path: allow ? "C:\\Users\\Ali\\Documents\\Super App\\" + name : "", size: 5126, formulas: 5, formulas_ok: 5, failed: [], money: PREVIEW_MONEY, rtl: false, template: "", tries: 1 };
    const done: ToolNote = { tool: "make_file", ok: allow, input: name.replace(/\.\w+$/, ""), output: allow ? "saved" : "money_no", file };
    return {
      events: [["done", done]] as ["call" | "done", ToolNote][],
      answer: word ? "I wrote the letter to Al-Sayer Group in Arabic on your letterhead (preview)." : allow ? "Done: the quote for Al-Sayer Group comes to 9,834.23 KWD with VAT (preview)." : "OK, I didn't make it. What should I change (preview)?",
      check: { numbers: !word && allow ? 1 : 0, unknown: [], verdict: "ok" },
    };
  };
}

/** PDF-U1 + DOC-U2/U3 preview: the real maker's Arabic quote (6,350.000 KWD). Try 1 had a table too wide for
 *  the page (caught by code, sent back to the AI); try 2 is the one Ali sees, with what was checked and fixed. */
function previewPdf() {
  const name = "Quote Al-Sayer.pdf";
  const money: [string, string, string][] = [["LTM 1100 day rate", "6,000.000", "D2"], ["Transport to site and back", "350.000", "D3"], ["Total", "6,350.000", "D4"]];
  return async (emit: (e: ChatEvent) => void) => {
    emit({ kind: "checking" });
    const call: ToolNote = { tool: "make_file", ok: false, input: "Quote Al-Sayer", output: "" };
    emit({ kind: "tool", phase: "call", note: call });
    await new Promise((r) => setTimeout(r, 300));
    const fixed: [string, string, string][] = [["0", "missing", "C7"], ["0", "missing", "C8"]];
    const tryOne: ToolNote = { ...call, output: "pages_failed", file: { kind: "pdf", name, path: "", size: 0, formulas: 3, formulas_ok: 3, failed: [], money: [], rtl: true, template: "", tries: 1, pages: 1, problems: fixed } };
    emit({ kind: "tool", phase: "done", note: tryOne });
    emit({ kind: "tool", phase: "call", note: call });
    const allow = await new Promise<boolean>((res) => { previewCodeAnswer = res; emit({ kind: "code_ask", ask: { id: 3, why: "money", purpose: name, code: "", files: [], money } }); });
    previewCodeAnswer = null;
    const file: FileDetail = { kind: "pdf", name, path: allow ? "C:\\Users\\Ali\\Documents\\Super App\\" + name : "", size: 32898, formulas: 3, formulas_ok: 3, failed: [], money, rtl: true, template: "", tries: 2,
      pages: 1, pictures: [PREVIEW_PAGE_1], checked: ["words", "numbers", "edges", "empty pages"], problems: [], fixed, paper: "Nile gold" };
    const done: ToolNote = { tool: "make_file", ok: allow, input: "Quote Al-Sayer", output: allow ? "saved" : "money_no", file };
    return {
      events: [["done", done]] as ["call" | "done", ToolNote][],
      answer: allow ? "Done: the quote for Al-Sayer Group as a PDF, 6,350.000 KWD (preview)." : "OK, I didn't make it. What should I change (preview)?",
      check: { numbers: allow ? 1 : 0, unknown: [], verdict: "ok" },
    };
  };
}

/** DS1 + DS5 preview: Ali's fleet deck from the real design engine (app/sidecar/files/design.py, Nile gold).
 *  Try 1 put 9 long bullets on one slide (caught by the design check on the saved file, sent back); try 2 is
 *  the deck Ali sees: score 100, with its brief in the "Design" fold. Real: Rust + Python. */
function previewDeck() {
  const name = "Fleet Al-Sayer.pptx";
  return async (emit: (e: ChatEvent) => void) => {
    emit({ kind: "checking" });
    const call: ToolNote = { tool: "make_file", ok: false, input: "Fleet Al-Sayer", output: "" };
    emit({ kind: "tool", phase: "call", note: call });
    // DS3/DS3b: Ali picks one of three looks of the first slide before the deck is made
    const look = await previewLooks(emit);
    if (!look) {
      return { events: [["done", { ...call, output: "looks_stopped", file: { kind: "pptx", name, path: "", size: 0, formulas: 0, formulas_ok: 0, failed: [], money: [], rtl: false, template: "", tries: 1 } }]] as ["call" | "done", ToolNote][], answer: "OK, I didn't make the deck. Tell me what you'd like it to look like (preview).", check: { numbers: 0, unknown: [], verdict: "ok" } };
    }
    await new Promise((r) => setTimeout(r, 300));
    const fixed: [string, string, string][] = [["2", "too_many", "9 bullets (this layout shows 8)"], ["2", "too_many_words", "118 words (at most 40)"]];
    const brief = { theme: look.label, mood: "heavy, trustworthy", colors: ["#0B2A2E", "#F3EFE4", "#E9B949", "#3E8F8A"], fonts: ["Segoe UI Semibold", "Segoe UI"], motif: "mobile", changed: [] as string[] };
    const tryOne: ToolNote = { ...call, output: "design_failed", file: { kind: "pptx", name, path: "", size: 0, formulas: 0, formulas_ok: 0, failed: [], money: [], rtl: false, template: "", tries: 1,
      design: { ...brief, score: 81, pass: false, checks: [], problems: fixed, layouts: ["title", "bullets"] } } };
    emit({ kind: "tool", phase: "done", note: tryOne });
    emit({ kind: "tool", phase: "call", note: call });
    await new Promise((r) => setTimeout(r, 300));
    const file: FileDetail = { kind: "pptx", name, path: "C:\\Users\\Ali\\Documents\\Super App\\" + name, size: 61540, formulas: 2, formulas_ok: 2, failed: [], money: [], rtl: false, template: "", tries: 2, fixed, pictures: previewLooksData()?.cards?.[look.look] ?? [],
      design: { ...brief, score: 100, pass: true, problems: [], layouts: ["title", "big", "chart", "process", "three", "table", "compare", "closing"],
        checks: [["fit", 25, 25], ["words", 15, 15], ["contrast", 15, 15], ["fonts", 10, 10], ["margins", 10, 10], ["variety", 10, 10], ["visuals", 15, 15]] } };
    const done: ToolNote = { tool: "make_file", ok: true, input: "Fleet Al-Sayer", output: "saved", file };
    return {
      events: [["done", done]] as ["call" | "done", ToolNote][],
      answer: "Done: an 8-slide deck about your fleet for Al-Sayer Group, in " + look.label + ", with the quote (6,350.000 KWD) and a chart of your cranes by brand (preview).",
      check: { numbers: 1, unknown: [], verdict: "ok" },
    };
  };
}

/** The preview's looks: real pictures from the real maker when the screenshot script passes them in
 *  (scripts/shot_looks.cjs), else colour swatches. Never part of the app's real answers. */
interface PreviewLooks { looks: LookView[]; cards?: Record<string, string[]> }
const previewLooksData = (): PreviewLooks | undefined => (globalThis as unknown as { __SA_LOOKS?: PreviewLooks }).__SA_LOOKS;

let previewLookFirst = "";
async function previewLooks(emit: (e: ChatEvent) => void): Promise<LookView | null> {
  const swatch = (look: string, label: string): LookView => {
    const [a, b] = look.split("+");
    const c = asst.THEME_COLORS[a] ?? asst.THEME_COLORS.nile;
    return { look, label: b ? `${label}` : label, colors: [c[0], c[2], c[1], (asst.THEME_COLORS[b ?? a] ?? c)[1]], fonts: ["Segoe UI Semibold", "Segoe UI"], picture: "" };
  };
  const all: LookView[] = previewLooksData()?.looks ?? [["nile", "Nile gold"], ["steel", "Site steel"], ["blueprint", "Blueprint"], ["desert", "Desert"], ["plain", "Plain"], ["nile+steel", "Nile gold colours, Site steel style"]].map(([k, l]) => swatch(k, l));
  // the same order as design.looks_for: the assistant's (or the brief's) look, then the others
  all.sort((a, b) => Number(b.look === previewLookFirst) - Number(a.look === previewLookFirst));
  let shown: string[] = [];
  let round: LookView[] = all.slice(0, 3);
  for (let r = 1; r <= 12; r++) {
    const left = all.filter((l) => !shown.includes(l.look) && !round.some((x) => x.look === l.look));
    const answer = await new Promise<string | null>((res) => { previewLooksAnswer = res; emit({ kind: "looks_ask", ask: { id: 100 + r, looks: round, more: left.length > 0, round: r } }); });
    previewLooksAnswer = null;
    if (!answer) return null;
    if (answer.startsWith("use:")) return round.find((l) => l.look === answer.slice(4)) ?? null;
    if (answer === "more") { shown = [...shown, ...round.map((l) => l.look)]; round = left.slice(0, 3); continue; }
    const [c, st] = answer.slice(4).split("+");
    const name = c === st ? c : `${c}+${st}`;
    const mix = all.find((l) => l.look === name) ?? swatch(name, name);
    round = [mix, ...round.filter((l) => l.look !== name)].slice(0, 3);
  }
  return null;
}

/** M-U1/M-U2/M-U4 preview (Ali's M4 example): a small fact saves by itself, the price asks first; "forget
 *  everything about Al-Sayer" lists the facts and asks. Real: the model + memory_store.rs in Rust. */
function previewMemory(text: string) {
  const forget = /forget|انسى/i.test(text);
  return async (emit: (e: ChatEvent) => void) => {
    emit({ kind: "checking" });
    const events: ["call" | "done", ToolNote][] = [];
    if (forget) {
      emit({ kind: "tool", phase: "call", note: { tool: "forget", ok: false, input: "Al-Sayer", output: "" } });
      const facts: [string, string, string][] = [["clients", "Al-Sayer Group pays after 30 days", "2"], ["prices", "LTM 1100 · Kuwait (Al-Sayer) · day rate 1,200 KWD", "3"]];
      const yes = await new Promise<boolean>((res) => { previewCodeAnswer = res; emit({ kind: "code_ask", ask: { id: 4, why: "forget", purpose: "Al-Sayer", code: "", files: [], facts } }); });
      previewCodeAnswer = null;
      events.push(["done", { tool: "forget", ok: true, input: "Al-Sayer", output: yes ? "forgot" : "kept", forgot: yes ? [2, 3] : [] }]);
      return { events, answer: yes ? "Done: I forgot both facts about Al-Sayer. They are in the Memory trash if you need them back (preview)." : "OK, I kept them (preview).", check: { numbers: 0, unknown: [], verdict: "ok" } as ToolCheck };
    }
    const small = "Al-Sayer Group pays after 30 days";
    const price = "LTM 1100 · Kuwait · day rate 1,200 KWD";
    events.push(["done", { tool: "remember", ok: true, input: small, output: "saved", group: "clients", memory_id: 2 }]);
    emit({ kind: "tool", phase: "done", note: events[0][1] });
    emit({ kind: "tool", phase: "call", note: { tool: "remember", ok: false, input: price, output: "" } });
    const yes = await new Promise<boolean>((res) => { previewCodeAnswer = res; emit({ kind: "code_ask", ask: { id: 3, why: "price", purpose: price, code: "", files: [], facts: [["prices", price, ""]] } }); });
    previewCodeAnswer = null;
    events.push(["done", yes ? { tool: "remember", ok: true, input: price, output: "saved", group: "prices", memory_id: 3 } : { tool: "remember", ok: false, input: price, output: "price_no", group: "prices" }]);
    return { events: events.slice(1), answer: yes ? "Got it: Al-Sayer pays after 30 days, and the LTM 1100 day rate there is 1,200 KWD (preview)." : "Got it: Al-Sayer pays after 30 days. I didn't keep the price, as you said (preview).", check: { numbers: yes ? 3 : 1, unknown: [], verdict: "ok" } as ToolCheck };
  };
}

/** LC3 preview: on the supplier portal, typing runs at once; "Request a quote" (a send) shows the Allow-once card. Real: tool_box.rs site_act. */
function previewSiteAct() {
  return async (emit: (e: ChatEvent) => void) => {
    emit({ kind: "checking" });
    emit({ kind: "tool", phase: "done", note: { tool: "read_site", ok: true, input: "Spare-parts supplier portal", output: "2,140 letters" } });
    emit({ kind: "tool", phase: "call", note: { tool: "site_act", ok: false, input: "Spare-parts supplier portal · 4 steps", output: "" } });
    const steps = "1. open /rfq\n2. type “A-77/2” into “Part number”\n3. type “2” into “Quantity”\n4. click “Request a quote”";
    const yes = await new Promise<boolean>((res) => { previewCodeAnswer = res; emit({ kind: "code_ask", ask: { id: 6, why: "site", purpose: "Spare-parts supplier portal · send", code: steps, files: [], facts: [["send", "Spare-parts supplier portal", "parts.example.com"]] } }); });
    previewCodeAnswer = null;
    const made: ToolNote = { tool: "site_act", ok: yes, input: "Spare-parts supplier portal · 4 steps", output: yes ? "done 3 of 3" : "refused:ali_said_no" };
    return { events: [["done", made]] as ["call" | "done", ToolNote][], answer: yes ? "Done: the portal says “Quote request received · ref RQ-55” for 2 × A-77/2. Source: Spare-parts supplier portal (preview)." : "OK, I didn't send the quote request (preview).", check: { numbers: 0, unknown: [], verdict: "ok" } as ToolCheck };
  };
}

/** MC1 preview (Ali's example): reading Notion runs at once; making a page shows the Allow-once card. Real: mcp_desk.rs. */
function previewMcp() {
  return async (emit: (e: ChatEvent) => void) => {
    emit({ kind: "checking" });
    const read: ToolNote = { tool: "outside_tool", ok: true, input: "Notion · API-query-data-source", output: "done" };
    emit({ kind: "tool", phase: "done", note: read });
    const args = JSON.stringify({ parent: { database_id: "Site visits" }, properties: { Name: "Ahmadi GC-15 · 12 Dec", Crane: "LTM 1100", Status: "Planned" } }, null, 2);
    emit({ kind: "tool", phase: "call", note: { tool: "outside_tool", ok: false, input: "Notion · API-post-page", output: "" } });
    const yes = await new Promise<boolean>((res) => { previewCodeAnswer = res; emit({ kind: "code_ask", ask: { id: 5, why: "mcp", purpose: "Notion · API-post-page", code: args, files: [], facts: [["send", "Notion", "API-post-page"]] } }); });
    previewCodeAnswer = null;
    const made: ToolNote = { tool: "outside_tool", ok: yes, input: "Notion · API-post-page", output: yes ? "done" : "refused:ali_said_no" };
    return { events: [["done", made]] as ["call" | "done", ToolNote][], answer: yes ? "Done: I added “Ahmadi GC-15 · 12 Dec” (LTM 1100, Planned) to your Site visits in Notion. Source: Notion (preview)." : "OK, I didn't add it to Notion (preview).", check: { numbers: 0, unknown: [], verdict: "ok" } as ToolCheck };
  };
}

// K-U3 preview: what the skill creator's answer looks like (a real one is written by the model).
const PREVIEW_MADE = "---\nname: crane-daily-check\ndescription: Daily crane safety check before work. Use for فحص الونش اليومي.\n---\n1. Wire rope: broken wires, kinks, rust.\n2. Hooks: cracks, the safety latch.\n3. Hydraulics: leaks, hose damage.\n4. Load test result from the last inspection.\n5. Fail the check if any hook has a crack.\n";
const PREVIEW_CREATOR = {
  en: "This is a preview of the skill creator. I wrote the skill and tried it on 3 example checks: 3/3 right.\n\n```skill\n" + PREVIEW_MADE + "```\n\nPress \"Save to my skills\" below to keep it.",
  ar: "ده عرض تجريبي لصانع المهارات. كتبت المهارة وجرّبتها على ٣ فحوصات: ٣ من ٣ صح.\n\n```skill\n" + PREVIEW_MADE + "```\n\nدوس «احفظ في مهاراتي» تحت عشان تحتفظ بيها.",
};

// ---- Settings → Tester (T1, src-tauri/src/tester_desk.rs): newer signed screens without reinstalling ----
export interface TesterInfo { enabled: boolean; set_up: boolean; has_key: boolean; active: string | null; ready: string[]; api: number }
export interface TesterFound { commit: string; built: string; files: number }
/** In the browser preview the section shows only when asked for (localStorage sa_preview_tester = "1"). */
function previewTester(): boolean { try { return localStorage.getItem("sa_preview_tester") === "1"; } catch { return false; } }
let previewT: TesterInfo = { enabled: false, set_up: true, has_key: true, active: null, ready: [], api: 1 };
export async function testerInfo(): Promise<TesterInfo> {
  if (inTauri()) return invoke<TesterInfo>("tester_info");
  return { ...previewT, enabled: previewTester(), ready: [...previewT.ready] };
}
export async function testerSetKey(key: string): Promise<void> {
  if (inTauri()) { await invoke("tester_set_key", { key }); return; }
  if (key.trim().length < 20) throw "bad_key";
  previewT = { ...previewT, has_key: true };
}
export async function testerRemoveKey(): Promise<void> {
  if (inTauri()) { await invoke("tester_remove_key"); return; }
  previewT = { ...previewT, has_key: false };
}
/** Downloads, checks and unpacks the newest screens; nothing is used until "Use them". Errors are codes. */
export async function testerCheck(): Promise<TesterFound> {
  if (inTauri()) return invoke<TesterFound>("tester_check");
  if (!previewT.has_key) throw "no_key";
  await new Promise((r) => setTimeout(r, 400));
  previewT = { ...previewT, ready: ["a91f0c2"] };
  return { commit: "a91f0c2", built: "2026-12-05T14:05:00Z", files: 39 };
}
export async function testerUse(commit: string): Promise<void> {
  if (inTauri()) { await invoke("tester_use", { commit }); return; }
  previewT = { ...previewT, active: commit };
}
export async function testerBack(): Promise<void> {
  if (inTauri()) { await invoke("tester_back"); return; }
  previewT = { ...previewT, active: null };
}

// ---- DOC-U5 preview (Ali's examples on the combined page; the real work is own_files.py, checked in Python) ----
const SAVE = "C:\\Users\\Ali\\Documents\\Super App\\";
const INVOICE_PAGES = [1, 1, 2, 1, 3, 1, 1, 2, 1, 1, 1, 2]; // 12 PDFs = 17 pages
function previewOwn(text: string, files: AttachView[]) {
  const named = !files.length && /al-sayer quote.*terms|merge the al-sayer/i.test(text);
  const folder = files.find((f) => f.kind === "folder" && f.name === "Invoices Nov");
  const word = /7 days|٧ أيام|7 أيام/i.test(text);
  const fill = /\bfill\b|املأ/i.test(text);
  const split = /\bsplit\b|قسم/i.test(text);
  if (!named && !folder && !word && !fill && !split) return null;
  return async (emit: (e: ChatEvent) => void) => {
    emit({ kind: "plan", job: "General", sure: true, model: "brain", why: "best", unload: [] });
    const notes: ToolNote[] = [];
    const run = async (input: string, done: (n: ToolNote) => ToolNote) => {
      const call: ToolNote = { tool: "own_file", ok: false, input, output: "" };
      emit({ kind: "tool", phase: "call", note: call });
      await new Promise((r) => setTimeout(r, 250));
      const n = done(call);
      notes.push(n);
      emit({ kind: "tool", phase: "done", note: n });
      return n;
    };
    let answer = "";
    if (named) {
      // U5: found in Documents/Super App → asked first; nothing is touched before the tap
      const yes = await new Promise<boolean>((res) => { previewCodeAnswer = res; emit({ kind: "code_ask", ask: { id: 11, why: "use_files", purpose: "Documents/Super App", code: "", files: [["Quote Al-Sayer.pdf", 32_898], ["Terms.pdf", 41_200]] } }); });
      previewCodeAnswer = null;
      const n = await run("merge: Quote Al-Sayer.pdf, Terms.pdf", (c) => yes
        ? { ...c, ok: true, output: "merge", own: { op: "merge", made: [{ name: "Quote Al-Sayer (merged).pdf", path: SAVE + "Quote Al-Sayer (merged).pdf", kind: "pdf", size: 71_640, pages: 3, pictures: [PREVIEW_PAGE_1], office: "" }], from: [["Quote Al-Sayer.pdf", 1], ["Terms.pdf", 2]], filled: [], left_empty: [], changes: [] } }
        : { ...c, output: "refused:not_allowed" });
      answer = n.ok ? "Done: the Al-Sayer quote and the Terms are one PDF now, 3 pages (preview)." : "OK, I didn't use them. Add the files you mean with 📎 (preview).";
    } else if (folder) {
      await run("merge: Invoices Nov", (c) => ({ ...c, ok: true, output: "merge", own: { op: "merge", made: [{ name: "Invoices Nov (merged).pdf", path: SAVE + "Invoices Nov (merged).pdf", kind: "pdf", size: 2_861_000, pages: 17, pictures: [], office: "" }], from: INVOICE_PAGES.map((p, i) => [`Invoices Nov/Invoice ${String(i + 1).padStart(2, "0")}.pdf`, p] as [string, number]), filled: [], left_empty: [], changes: [] } }));
      answer = "Done: all 12 invoices are in one PDF, 17 pages, in date order (preview).";
    } else if (word) {
      const m: ToolNote = { tool: "maths", ok: true, input: "calc: 7*1200.000+350.000", output: "8750", checked: true };
      emit({ kind: "tool", phase: "call", note: { ...m, ok: false, output: "" } });
      emit({ kind: "tool", phase: "done", note: m });
      notes.push(m);
      await run("replace: Letter Al-Sayer.docx", (c) => ({ ...c, ok: true, output: "replace", own: { op: "replace", made: [{ name: "Letter Al-Sayer (edited).docx", path: SAVE + "Letter Al-Sayer (edited).docx", kind: "docx", size: 36_990, pages: 0, pictures: [], office: "office_missing" }], from: [], filled: [], left_empty: [], changes: [["5 days", "7 days", 1], ["6,000.000", "8,400.000", 1], ["6,350.000", "8,750.000", 1]] } }));
      answer = "Done: 7 days now. 7 × 1,200.000 = 8,400.000 + 350.000 transport = 8,750.000 KWD (preview).";
    } else if (fill) {
      await run("fill: KOC permit form.pdf", (c) => ({ ...c, ok: true, output: "fill", own: { op: "fill", made: [{ name: "KOC permit form (filled).pdf", path: SAVE + "KOC permit form (filled).pdf", kind: "pdf", size: 90_114, pages: 1, pictures: [], office: "" }], from: [], filled: [["Client", "مجموعة الساير"], ["Crane", "LTM 1100"], ["Date", "06/12/2026"]], left_empty: ["Permit no.", "Signature"], changes: [] } }));
      answer = "Done: 3 boxes filled. The permit number and signature are left for you (preview).";
    } else {
      await run("split: Fleet brochure.pdf", (c) => ({ ...c, ok: true, output: "split", own: { op: "split", made: [{ name: "Fleet brochure (part 1).pdf", path: SAVE + "Fleet brochure (part 1).pdf", kind: "pdf", size: 402_100, pages: 4, pictures: [], office: "" }, { name: "Fleet brochure (part 2).pdf", path: SAVE + "Fleet brochure (part 2).pdf", kind: "pdf", size: 811_300, pages: 8, pictures: [], office: "" }], from: [["Fleet brochure.pdf", 12]], filled: [], left_empty: [], changes: [] } }));
      answer = "Done: two files, pages 1–4 and 5–12 (preview).";
    }
    emit({ kind: "token", text: answer });
    previewKeep({ user: text, files, tools: notes, answer, thinking: "", job: "General", model: "brain", why: "best", finish: "stop", first_ms: 40, total_ms: 400, load_ms: 0, ask: null });
    emit({ kind: "done", model: "brain", finish: "stop", first_ms: 40, total_ms: 400, load_ms: 0 });
  };
}

// ---------- LIB preview (browser only): "What must I check before setting the outriggers?" ----------
async function previewLibrary(text: string, emit: (e: ChatEvent) => void): Promise<void> {
  const { libraryChoice } = await import("./library");
  const chosen = await libraryChoice();
  const everything = /each book|every book|everything/i.test(text);
  emit({ kind: "plan", job: "General", sure: true, model: "brain", why: "best", unload: [] });
  emit({ kind: "library", using: { id: "p-crane", name: "Crane manuals", how: chosen ? "chosen" : "auto" } });
  const ans = "Before the outriggers go out, walk the area first. The ground under each pad must be firm and level [Mobile Crane Operating Manual, p. 42]. "
    + "Keep at least 1 m between a pad and the edge of any excavation [Mobile Crane Operating Manual, p. 42]. "
    + "No overhead power line may be inside the working radius; keep 6 m from lines up to 33 kV [Site Safety Rules 2024, p. 7]. "
    + "Use timber mats under every pad on asphalt [Rigging and Lifting Handbook, p. 118].";
  for (const w of ans.split(/(?<= )/)) { emit({ kind: "token", text: w }); await new Promise((r) => setTimeout(r, 4)); }
  const c = (cite: string, book: number, title: string, page: string, mark: string, ok = true, problem = "") => ({ cite, book, title, page, mark, ok, problem });
  emit({ kind: "citations", citations: { library: "p-crane", name: "Crane manuals", tries: 3, books: everything ? 18 : 0, nothing: everything ? 15 : 0, error: "", unread: [{ book: 4, title: "LTM 1100 service manual (scan)", pages: 46 }], cites: [
    c("[Mobile Crane Operating Manual, p. 42]", 1, "Mobile Crane Operating Manual", "42", "The ground under each pad must be firm and level"),
    c("[Mobile Crane Operating Manual, p. 42]", 1, "Mobile Crane Operating Manual", "42", "Keep at least 1 m between a pad and the edge of any excavation"),
    c("[Site Safety Rules 2024, p. 7]", 3, "Site Safety Rules 2024", "7", "No overhead power line may be inside the working radius; keep 6 m from lines up to 33 kV"),
    c("[Rigging and Lifting Handbook, p. 118]", 2, "Rigging and Lifting Handbook", "118", "Use timber mats under every pad on asphalt", false, "quote_not_on_page"),
  ] } });
  emit({ kind: "done", model: "brain", finish: "stop", first_ms: 640, total_ms: 3_900, load_ms: 0 });
}

async function previewHeard(emit: (e: ChatEvent) => void, ar: boolean): Promise<void> {
  const { PREVIEW_LINES } = await import("./transcriber");
  const wait = (ms: number) => new Promise((r) => setTimeout(r, ms));
  for (const d of [0, 9, 18, 27]) { emit({ kind: "hearing", name: "Site call 07-12", done_s: d, total_s: 27 }); await wait(60); }
  emit({ kind: "heard", heard: { id: "p1", name: "Site call 07-12", seconds: 27, lines: PREVIEW_LINES, names: { "Speaker 1": "Hany" }, model: "Qwen3-ASR 1.7B Q8_0", cut_short: false } });
  emit({ kind: "plan", job: ar ? "EgyptianArabic" : "General", sure: true, model: ar ? "jais" : "brain", why: "best", unload: [] });
  const answer = ar
    ? "المطلوب:\n- ألواح خشب 1.2 × 1.2 متر تحت رجول الونش عند الركن الشمالي [0:06]\n- متبدأش الرفع غير لما المهندس يشوف الصور [0:13]\n- هاني يبعت الصور خلال 10 دقايق [0:21] (السطر ده مش أكيد)"
    : "To do:\n- Wooden pads 1.2 × 1.2 m under the outriggers at the north corner [0:06]\n- No lifting before the photos are seen [0:13]\n- Hany sends the photos in 10 minutes [0:21] (this line is not sure)";
  for (const w of answer.split(/(?<= )/)) { emit({ kind: "token", text: w }); await wait(4); }
  emit({ kind: "done", model: ar ? "jais" : "brain", finish: "stop", first_ms: 640, total_ms: 3900, load_ms: 0 });
}
