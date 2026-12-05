// Talks to the Rust chat desk (src-tauri/src/chat.rs). The answer arrives word by word as "chat" events.
// Outside the app (browser previews, screenshots) a clearly labelled preview plays an example instead.
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { inTauri } from "./engine";

export type ChatEvent =
  | { kind: "plan"; job: string; sure: boolean; model: string; why: string; unload: string[] }
  | { kind: "loading"; model: string }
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
  | { kind: "done"; model: string; finish: string; first_ms: number | null; total_ms: number; load_ms: number }
  | { kind: "error"; code: string; detail: string };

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
}
export interface MoneyAsk { why: "amount" | "currency" | "target" | "unsure" | string; word: string; choices: MoneyChoice[] }

/** Ali's answer to the web card: search exactly these lines, or answer without internet. */
export type WebChoice = { kind: "search"; queries: string[] } | { kind: "no_web" };

/** Listen to the answer's events; returns a function that stops listening. */
export async function onChat(cb: (e: ChatEvent) => void): Promise<() => void> {
  if (inTauri()) return listen<ChatEvent>("chat", (e) => cb(e.payload));
  previewListeners.push(cb);
  return () => { previewListeners = previewListeners.filter((x) => x !== cb); };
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
export interface SendOpts { depth?: Depth; refresh?: boolean; /** Ali's money button, this question only. */ money?: MoneyFix }

export async function sendChat(text: string, web?: WebChoice, opts: SendOpts = {}): Promise<void> {
  if (inTauri()) return invoke("chat_send", { text, hasImage: false, today: today(), clock: clock(), web: web ?? null, depth: opts.depth ?? null, refresh: opts.refresh ?? false, money: opts.money ?? null });
  return previewAnswer(text, web, opts);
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

export async function stopChat(): Promise<void> {
  if (inTauri()) await invoke("chat_stop");
  else previewStop = true;
}

export async function clearChat(): Promise<void> {
  if (inTauri()) await invoke("chat_clear");
  else previewCurrent = null;
}

// ---- Saved chats (src-tauri/src/chats.rs): one file per chat, on this laptop only ----
export interface SavedTurn {
  user: string; answer: string; thinking: string; job: string; model: string; why: string; finish: string;
  first_ms: number | null; total_ms: number; load_ms: number; ask: [string, string] | null;
  money?: MoneyCard | null; money_ask?: MoneyAsk | null;
  web?: { query: string; at: string; sources: Source[]; failed: string | null; understood?: string; depth?: string; steps?: [string, string][]; checked?: CheckedNum[]; cites?: CheckedCite[]; copies?: [number, number][]; saved?: SavedFrom | null } | null;
}
export interface SavedChat { id: string; title: string; created_ms: number; updated_ms: number; turns: SavedTurn[] }
export interface ChatRow { id: string; title: string; updated_ms: number; turns: number }

/** Newest first; with a query, only matching chats (Arabic spelling variants match too). */
export async function listChats(query = ""): Promise<ChatRow[]> {
  if (inTauri()) return invoke<ChatRow[]>("chat_list", { query });
  const q = query.trim().toLowerCase();
  return previewChats
    .filter((c) => !q || [c.title, ...c.turns.flatMap((t) => [t.user, t.answer])].join(" ").toLowerCase().includes(q))
    .map((c) => ({ id: c.id, title: c.title, updated_ms: c.updated_ms, turns: c.turns.length }))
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
  const isMoney = fix || /1\.500|يورو.*جنيه|euro.*(pound|EGP)|دينار|ريال|riyal/i.test(text);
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
          others: fix ? [] : [{ kind: "amount", fix: { amount: "1.5", from: "EUR", to: "EGP" } }] };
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

async function previewAnswer(text: string, web?: WebChoice, opts: SendOpts = {}): Promise<void> {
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
  // U1–U6 preview: Ali's own example (the real reading, rate and maths are done in Rust)
  const pm = previewMoney(text, opts.money);
  if (pm) return pm(emit, text);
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
  emit({ kind: "plan", job: ar ? "EgyptianArabic" : "General", sure: true, model: ar ? "jais" : "brain", why: "best", unload: [] });
  const deep = !!searched && opts.depth === "deep";
  const words = (deep ? PREVIEW_DEEP_ANSWER[ar ? "ar" : "en"] : searched
    ? (ar ? "ده رد تجريبي في المعاينة: السعر 48.50 [1] و 12.27 [2]. الرد الحقيقي هييجي من الموديل على اللابتوب." : "This is a preview answer: the rate is 48.50 [1] and 12.27 [2]. The real answer comes from the model on your laptop.")
    : (ar ? "ده رد تجريبي في المعاينة. الرد الحقيقي هييجي من الموديل على اللابتوب." : "This is a preview answer. The real answer comes from the model on your laptop.")).split(/(?<= )/);
  const t0 = performance.now();
  let first: number | null = null;
  let said = "";
  for (const w of words) {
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
  previewKeep({ user: text, answer: said, thinking: "", job: ar ? "EgyptianArabic" : "General", model: ar ? "jais" : "brain", why: "best", finish: previewStop ? "stopped_by_you" : "stop", first_ms: first, total_ms: total, load_ms: 0, ask: null, web: searched && { ...searched, failed: null, checked, cites, copies, depth: opts.depth ?? "balanced" } });
  emit({ kind: "done", model: ar ? "jais" : "brain", finish: previewStop ? "stopped_by_you" : "stop", first_ms: first, total_ms: total, load_ms: 0 });
}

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
