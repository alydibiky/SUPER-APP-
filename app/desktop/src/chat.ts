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

export async function sendChat(text: string): Promise<void> {
  if (inTauri()) return invoke("chat_send", { text, hasImage: false });
  return previewAnswer(text);
}

export async function stopChat(): Promise<void> {
  if (inTauri()) await invoke("chat_stop");
  else previewStop = true;
}

export async function clearChat(): Promise<void> {
  if (inTauri()) await invoke("chat_clear");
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
  for (const w of words) {
    if (previewStop) break;
    await new Promise((r) => setTimeout(r, 40));
    first ??= Math.round(performance.now() - t0);
    emit({ kind: "token", text: w });
  }
  emit({ kind: "done", model: ar ? "jais" : "brain", finish: previewStop ? "stopped_by_you" : "stop", first_ms: first, total_ms: Math.round(performance.now() - t0), load_ms: 0 });
}
