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
  | { kind: "web_ask"; reason: string; query: string; clean: string | null; private: string[]; no_key: boolean }
  | { kind: "searching"; query: string; reason: string }
  | { kind: "sources"; query: string; at: string; sources: Source[] }
  | { kind: "web_failed"; code: string }
  | { kind: "done"; model: string; finish: string; first_ms: number | null; total_ms: number; load_ms: number }
  | { kind: "error"; code: string; detail: string };

/** One web page behind an answer. `opened`: the page itself was read, not only its short summary. */
export interface Source { title: string; url: string; opened: boolean }

/** Ali's answer to the web card: search exactly these words, or answer without internet. */
export type WebChoice = { kind: "search"; query: string } | { kind: "no_web" };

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

// ---- Settings → Internet (src-tauri/src/web_turn.rs). The key itself never comes back: only its end. ----
export interface WebSettings { auto: boolean; has_key: boolean; key_end: string }
let previewWeb: WebSettings & { key: string } = { auto: false, has_key: false, key_end: "", key: "" };
const shown = (w: typeof previewWeb): WebSettings => ({ auto: w.auto, has_key: w.has_key, key_end: w.key_end });

export async function getWebSettings(): Promise<WebSettings> {
  if (inTauri()) return invoke<WebSettings>("web_settings");
  return shown(previewWeb);
}

export async function setWebAuto(on: boolean): Promise<WebSettings> {
  if (inTauri()) return invoke<WebSettings>("web_set_auto", { on });
  previewWeb = { ...previewWeb, auto: on };
  return shown(previewWeb);
}

/** Save Ali's own key ("" removes it). Throws "Shape" when it can't be a key. */
export async function setWebKey(key: string): Promise<WebSettings> {
  if (inTauri()) return invoke<WebSettings>("web_set_key", { key });
  const k = key.trim();
  if ((k && (k.length < 8 || k.length > 200)) || /[^\x21-\x7e]/.test(k)) throw "Shape";
  previewWeb = { ...previewWeb, key: k, has_key: !!k, key_end: k.slice(-4) };
  return shown(previewWeb);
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
  web?: { query: string; at: string; sources: Source[]; failed: string | null } | null;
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
  let searched: { query: string; at: string; sources: Source[] } | null = null;
  if (!web && PREVIEW_WEB.test(text)) {
    const priv = text.match(PREVIEW_PRIVATE) ?? [];
    if (priv.length || !previewWeb.auto || !previewWeb.has_key) {
      const clean = priv.length ? text.replace(PREVIEW_PRIVATE, " ").split(/\s+/).filter(Boolean).join(" ") : null;
      const kinds = [...new Set(priv.map((p) => (/[,٬]/.test(p) ? "money" : /[A-Za-zء-ي]/.test(p) ? "name" : "phone")))].sort();
      return emit({ kind: "web_ask", reason: /الجو|weather/i.test(text) ? "weather" : "rate", query: typed, clean, private: kinds, no_key: !previewWeb.has_key });
    }
    web = { kind: "search", query: typed };
  }
  if (web?.kind === "search") {
    emit({ kind: "searching", query: web.query, reason: "rate" });
    await new Promise((r) => setTimeout(r, 400));
    if (previewStop) return emit({ kind: "error", code: "stopped", detail: "" });
    const at = clock();
    const sources: Source[] = [
      { title: ar ? "مصدر تجريبي (مش صفحة حقيقية)" : "Preview source (not a real page)", url: "https://example.com/preview-1", opened: true },
      { title: ar ? "مصدر تجريبي تاني" : "Another preview source", url: "https://www.example.org/preview-2", opened: false },
    ];
    emit({ kind: "sources", query: web.query, at, sources });
    searched = { query: web.query, at, sources };
  }
  emit({ kind: "plan", job: ar ? "EgyptianArabic" : "General", sure: true, model: ar ? "jais" : "brain", why: "best", unload: [] });
  const words = (ar ? "ده رد تجريبي في المعاينة. الرد الحقيقي هييجي من الموديل على اللابتوب." : "This is a preview answer. The real answer comes from the model on your laptop.").split(/(?<= )/);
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
  previewKeep({ user: text, answer: said, thinking: "", job: ar ? "EgyptianArabic" : "General", model: ar ? "jais" : "brain", why: "best", finish: previewStop ? "stopped_by_you" : "stop", first_ms: first, total_ms: total, load_ms: 0, ask: null, web: searched && { ...searched, failed: null } });
  emit({ kind: "done", model: ar ? "jais" : "brain", finish: previewStop ? "stopped_by_you" : "stop", first_ms: first, total_ms: total, load_ms: 0 });
}
