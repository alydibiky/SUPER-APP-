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
  | { kind: "understood"; text: string; route: string; deep: boolean }
  | { kind: "web_step"; step: string; detail: string }
  | { kind: "checked"; numbers: CheckedNum[] }
  | { kind: "searching"; query: string; reason: string }
  | { kind: "sources"; query: string; at: string; sources: Source[] }
  | { kind: "web_failed"; code: string }
  | { kind: "done"; model: string; finish: string; first_ms: number | null; total_ms: number; load_ms: number }
  | { kind: "error"; code: string; detail: string };

/** One web page behind an answer. `opened`: the page itself was read, not only its short summary. */
export interface Source { title: string; url: string; opened: boolean }

/** A number from the answer and the sources ([1] = 1) whose text holds it. Empty = couldn't confirm. */
export interface CheckedNum { shown: string; sources: number[] }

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

export async function sendChat(text: string, web?: WebChoice): Promise<void> {
  if (inTauri()) return invoke("chat_send", { text, hasImage: false, today: today(), clock: clock(), web: web ?? null });
  return previewAnswer(text, web);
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
  web?: { query: string; at: string; sources: Source[]; failed: string | null; understood?: string; steps?: [string, string][]; checked?: CheckedNum[] } | null;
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

/** Preview only: an example answer, played word by word, marked as a preview on screen. */
async function previewAnswer(text: string, web?: WebChoice): Promise<void> {
  const ar = /[؀-ۿ]/.test(text);
  const emit = (e: ChatEvent) => previewListeners.forEach((l) => l(e));
  previewStop = false;
  const typed = text.split(/\s+/).filter(Boolean).join(" ");
  let searched: { query: string; at: string; sources: Source[]; understood: string; steps: [string, string][] } | null = null;
  const understood = ar ? "عايز تعرف: " + typed.slice(0, 50) : "You want to know: " + typed.slice(0, 50);
  const lines = ar ? [typed, "dollar rate Egypt today"] : [typed, "سعر الدولار في مصر النهارده"];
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
    emit({ kind: "understood", text: understood, route: "search", deep: false });
    emit({ kind: "searching", query: web.queries.join(" · "), reason: "rate" });
    const steps: [string, string][] = [...web.queries.map((q): [string, string] => ["search", q]), ["read", "example.com"], ["read", "example.org"]];
    for (const [step, detail] of steps) {
      await new Promise((r) => setTimeout(r, 350));
      if (previewStop) return emit({ kind: "error", code: "stopped", detail: "" });
      emit({ kind: "web_step", step, detail });
    }
    const at = clock();
    const sources: Source[] = [
      { title: ar ? "مصدر تجريبي (مش صفحة حقيقية)" : "Preview source (not a real page)", url: "https://example.com/preview-1", opened: true },
      { title: ar ? "مصدر تجريبي تاني" : "Another preview source", url: "https://www.example.org/preview-2", opened: true },
    ];
    emit({ kind: "sources", query: web.queries.join(" · "), at, sources });
    searched = { query: web.queries.join(" · "), at, sources, understood, steps };
  }
  emit({ kind: "plan", job: ar ? "EgyptianArabic" : "General", sure: true, model: ar ? "jais" : "brain", why: "best", unload: [] });
  const words = (searched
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
  const checked: CheckedNum[] = searched ? [{ shown: "48.50", sources: [1] }, { shown: "12.27", sources: [] }] : [];
  if (checked.length && !previewStop) emit({ kind: "checked", numbers: checked });
  previewKeep({ user: text, answer: said, thinking: "", job: ar ? "EgyptianArabic" : "General", model: ar ? "jais" : "brain", why: "best", finish: previewStop ? "stopped_by_you" : "stop", first_ms: first, total_ms: total, load_ms: 0, ask: null, web: searched && { ...searched, failed: null, checked } });
  emit({ kind: "done", model: ar ? "jais" : "brain", finish: previewStop ? "stopped_by_you" : "stop", first_ms: first, total_ms: total, load_ms: 0 });
}
