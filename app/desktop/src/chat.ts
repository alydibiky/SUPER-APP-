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
  | { kind: "done"; model: string; finish: string; first_ms: number | null; total_ms: number; load_ms: number }
  | { kind: "error"; code: string; detail: string };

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

export async function sendChat(text: string): Promise<void> {
  if (inTauri()) return invoke("chat_send", { text, hasImage: false, today: today() });
  return previewAnswer(text);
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

/** Preview only: an example answer, played word by word, marked as a preview on screen. */
async function previewAnswer(text: string): Promise<void> {
  const ar = /[؀-ۿ]/.test(text);
  const emit = (e: ChatEvent) => previewListeners.forEach((l) => l(e));
  previewStop = false;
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
  previewKeep({ user: text, answer: said, thinking: "", job: ar ? "EgyptianArabic" : "General", model: ar ? "jais" : "brain", why: "best", finish: previewStop ? "stopped_by_you" : "stop", first_ms: first, total_ms: total, load_ms: 0, ask: null });
  emit({ kind: "done", model: ar ? "jais" : "brain", finish: previewStop ? "stopped_by_you" : "stop", first_ms: first, total_ms: total, load_ms: 0 });
}
